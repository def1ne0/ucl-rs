use rowan::{GreenNodeBuilder, Language, SyntaxNode};
use crate::docker::lexer::{lex, DockerToken, LexTok};
use crate::docker::syntax_kinds::{keyword_kind, DockerLang, DockerSyntax, DockerSyntaxNode};
use crate::{ParseError};

pub struct DockerParse {
    pub root: DockerSyntaxNode,
    pub errors: Vec<ParseError>,
}

pub fn parse_dockerfile(src: &str) -> DockerParse {
    let toks = lex(src);

    let mut parser = DockerParser {
        src,
        toks: &toks,
        pos: 0,
        last_end: 0,
        builder: GreenNodeBuilder::new(),
        errors: Vec::new(),
    };

    parser.run();

    DockerParse {
        root: SyntaxNode::new_root(parser.builder.finish()),
        errors: parser.errors,
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
enum LineKind {
    Blank,
    Comment,
    Instr(DockerSyntax),
    Invalid
}

struct DockerParser<'a, 'b> {
    src: &'a str,
    toks: &'b [LexTok],
    pos: usize,
    last_end: usize,
    builder: GreenNodeBuilder<'static>,
    errors: Vec<ParseError>,
}

impl<'a, 'b> DockerParser<'a, 'b> {
    fn peek(&self) -> Option<DockerToken> {
        self.toks.get(self.pos).map(|t| t.kind)
    }

    fn at_eof(&self) -> bool {
        self.pos >= self.toks.len()
    }

    fn start(&mut self, node: DockerSyntax) {
        self.builder.start_node(DockerLang::kind_to_raw(node));
    }

    fn finish(&mut self) {
        self.builder.finish_node();
    }

    fn eat(&mut self) {
        let tok = self.toks[self.pos];
        let kind: DockerSyntax = tok.kind.into();
        let text = &self.src[tok.span.0..tok.span.1];
        self.builder.token(DockerLang::kind_to_raw(kind), text);
        self.pos += 1;
        self.last_end = tok.span.1;
    }

    fn eat_kind(&mut self, kind: DockerToken) {
        if self.peek() == Some(kind) {
            self.eat();
        }
    }

    fn eat_while(&mut self, kind: DockerToken) {
        while self.peek() == Some(kind) {
            self.eat();
        }
    }

    fn push_err(&mut self, msg: &str, span: (usize, usize)) {
        self.errors.push(ParseError::new(msg, span));
    }

    /// Text of the token at index `i`
    fn word_text(&self, i: usize) -> &str {
        let src = self.src;
        let t = self.toks[i];
        &src[t.span.0..t.span.1]
    }

    fn line_kind(&self) -> LineKind {
        let mut i = self.pos;

        if let Some(t) = self.toks.get(i) {
            match t.kind {
                DockerToken::Comment => return LineKind::Comment,
                DockerToken::Newline => return LineKind::Blank,
                DockerToken::Whitespace => {
                    while matches!(self.toks.get(i).map(|t| t.kind), Some(DockerToken::Whitespace)) {
                        i += 1;
                    }
                }
                _ => {}
            }
        };

        match self.toks.get(i).map(|t| t.kind) {
            Some(DockerToken::Newline) | None => LineKind::Blank,
            Some(DockerToken::Comment) => LineKind::Comment,
            Some(DockerToken::Word) => {
                match keyword_kind(self.word_text(i)) {
                    Some(kind) => LineKind::Instr(kind),
                    None => LineKind::Invalid,
                }
            }
            _ => LineKind::Invalid
        }
    }

    fn run(&mut self) {
        self.start(DockerSyntax::N_DOCKER_FILE);

        while !self.at_eof() {
            match self.line_kind() {
                LineKind::Blank => self.parse_blank_line(),
                LineKind::Comment => self.parse_comment_line(),
                LineKind::Instr(kind) => self.parse_instr(kind),
                LineKind::Invalid => self.parse_invalid_line(),
            }
        }

        self.finish();
    }

    fn parse_blank_line(&mut self) {
        self.start(DockerSyntax::N_BLANK_LINE);
        self.eat_while(DockerToken::Whitespace);
        self.eat_kind(DockerToken::Newline);
        self.finish();
    }

    fn parse_comment_line(&mut self) {
        self.start(DockerSyntax::N_COMMENT_LINE);
        self.eat_while(DockerToken::Whitespace);
        self.eat_kind(DockerToken::Comment);
        self.eat_kind(DockerToken::Newline);
        self.finish();
    }

    fn parse_instr(&mut self, kind: DockerSyntax) {
        self.start(kind);
        self.eat_while(DockerToken::Whitespace);
        self.eat(); // word
        self.start(DockerSyntax::N_VALUE);

        // LINE_CONT token carries its own newline, so multi-line `RUN`
        // instructions are consumed as a single value
        while let Some(k) = self.peek() {
            if k == DockerToken::Newline {
                break;
            }

            self.eat();
        }

        self.finish();
        self.eat_kind(DockerToken::Newline);
        self.finish();
    }

    fn parse_invalid_line(&mut self) {
        let start = self.toks[self.pos].span.0;

        let word = if self.toks[self.pos].kind == DockerToken::Word {
            Some(self.word_text(self.pos).to_owned())
        } else {
            None
        };

        self.start(DockerSyntax::N_ERROR_LINE);

        while !self.at_eof() && self.peek() != Some(DockerToken::Newline) {
            self.eat();
        }

        let end = self.last_end.max(start);

        self.eat_kind(DockerToken::Newline);
        self.finish();

        let msg = match word {
            Some(w) => format!("unknown instruction `{w}`"),
            None => "invalid line: expected `INSTRUCTION args`".to_string(),
        };
        self.push_err(&msg, (start, end));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lossless_roundtrip() {
        let fixtures = [
            "FROM node:22\nRUN echo hi\n",
            "RUN apt-get update \\\n && apt-get install -y curl\n",
            "RUN echo a#b\n",
            "RUN echo x\\ y\n",
            "# syntax=docker/dockerfile:1\nFROM alpine\n",
            "CMD [\"sh\", \"-c\", \"echo hi\"]\n",
            "from ubuntu\n",
            "FOO bar\n",
            "",
            "\n\n",
            "   \n",
            "MAINTAINER a b\nCOPY --chown=1:1 a b\n",
            "RUN echo \\\n",
        ];
        for src in fixtures {
            let p = parse_dockerfile(src);
            assert_eq!(p.root.to_string(), src, "lossless failed for {src:?}");
        }
    }

    #[test]
    fn unknown_instruction_is_error() {
        let p = parse_dockerfile("FOO bar\n");
        assert_eq!(p.errors.len(), 1);
        assert_eq!(p.errors[0].msg, "unknown instruction `FOO`");
        assert_eq!(p.errors[0].span, (0, 7));
    }
}

