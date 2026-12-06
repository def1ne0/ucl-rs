use rowan::{GreenNodeBuilder, Language};
use crate::{
    parse_error::ParseError,
    env::lexer::{lex, EnvToken, LexTok},
    env::syntax_kinds::{EnvSyntax, EnvSyntaxNode, EnvLang}
};

pub struct EnvParse {
    pub root: EnvSyntaxNode,
    pub errors: Vec<ParseError>
}

pub fn parse(src: &str) -> EnvParse {
    let toks = lex(src);
    let mut parser = EnvParser {
        src,
        toks: &toks,
        pos: 0,
        last_end: 0,
        builder: GreenNodeBuilder::new(),
        errors: Vec::new()
    };
    parser.run();
    EnvParse {
        root: EnvSyntaxNode::new_root(parser.builder.finish()),
        errors: parser.errors,
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum LineKind {
    Blank,
    Comment,
    Entry,
    Invalid
}

struct EnvParser<'a, 'b> {
    src: &'a str,
    toks: &'b [LexTok],
    pos: usize,
    last_end: usize,
    builder: GreenNodeBuilder<'static>,
    errors: Vec<ParseError>,
}

impl EnvParser<'_, '_> {
    fn peek(&self) -> Option<EnvToken> {
        self.toks.get(self.pos).map(|t| t.kind)
    }

    fn at_eof(&self) -> bool {
        self.pos >= self.toks.len()
    }

    fn start(&mut self, node: EnvSyntax) {
        self.builder.start_node(EnvLang::kind_to_raw(node));
    }

    fn finish(&mut self) {
        self.builder.finish_node();
    }

    // TODO: prove that `self.pos` is a valid index
    fn eat(&mut self) {
        // UNSAFE
        let tok = unsafe { self.toks.get_unchecked(self.pos) };
        let kind: EnvSyntax = tok.kind.into();
        let text = &self.src[tok.span.0..tok.span.1];
        self.builder.token(EnvLang::kind_to_raw(kind), text);
        self.pos += 1;
        self.last_end = tok.span.1;
    }

    fn eat_kind(&mut self, kind: EnvToken) {
        if self.peek() == Some(kind) {
            self.eat();
        }
    }

    fn eat_while(&mut self, kind: EnvToken) {
        while self.peek() == Some(kind) {
            self.eat();
        }
    }

    fn push_err(&mut self, msg: &str, span: (usize, usize)) {
        self.errors.push(ParseError::new(msg, span));
    }

    fn line_kind(&self) -> LineKind {
        let mut i = self.pos;

        if let Some(t) = self.toks.get(i) {
            match t.kind {
                EnvToken::Comment => return LineKind::Comment,
                EnvToken::Newline => return LineKind::Blank,
                EnvToken::Whitespace => {
                    while matches!(self.toks.get(i).map(|t| t.kind), Some(EnvToken::Whitespace)) {
                        i += 1;
                    }
                }
                _ => {}
            }
        };

        match self.toks.get(i).map(|t| t.kind) {
            Some(EnvToken::Newline) | None => LineKind::Blank,
            Some(EnvToken::Comment) => LineKind::Comment,
            Some(EnvToken::Word) => {
                let mut j = i + 1;

                while matches!(self.toks.get(j).map(|t| t.kind), Some(EnvToken::Whitespace)) {
                    j += 1;
                }

                if matches!(self.toks.get(j).map(|t| t.kind), Some(EnvToken::Eq)) {
                    LineKind::Entry
                } else {
                    LineKind::Invalid
                }
            }
            _ => LineKind::Invalid
        }
    }

    fn run(&mut self) {
        self.start(EnvSyntax::N_ENV_FILE);

        while !self.at_eof() {
            match self.line_kind() {
                LineKind::Blank => self.parse_blank_line(),
                LineKind::Comment => self.parse_comment_line(),
                LineKind::Entry => self.parse_entry(),
                LineKind::Invalid => self.parse_invalid_line(),
            }
        }
        self.finish();
    }

    fn parse_blank_line(&mut self) {
        self.start(EnvSyntax::N_BLANK_LINE);
        self.eat_while(EnvToken::Whitespace);
        self.eat_kind(EnvToken::Newline);
        self.finish();
    }

    fn parse_comment_line(&mut self) {
        self.start(EnvSyntax::N_COMMENT_LINE);
        self.eat_while(EnvToken::Whitespace);
        self.eat_kind(EnvToken::Comment);
        self.eat_kind(EnvToken::Newline);
        self.finish();
    }

    fn parse_entry(&mut self) {
        self.start(EnvSyntax::N_ENTRY);
        self.eat_while(EnvToken::Whitespace);
        self.eat(); // key
        self.eat_while(EnvToken::Whitespace);
        self.eat(); // `=` (guarantied by `EnvParser::line_kind`)

        self.start(EnvSyntax::N_VALUE);

        while let Some(kind) = self.peek() {
            if matches!(kind, EnvToken::Newline | EnvToken::Comment) {
                break;
            }

            self.eat();
        }

        self.finish();
        self.eat_kind(EnvToken::Comment);
        self.eat_kind(EnvToken::Newline);
        self.finish();
    }

    fn parse_invalid_line(&mut self) {
        let start = self.toks[self.pos].span.0;
        self.start(EnvSyntax::N_ERROR_LINE);

        while !self.at_eof() && self.peek() != Some(EnvToken::Newline) {
            self.eat();
        }

        let end = self.last_end.max(start);
        self.eat_kind(EnvToken::Newline);
        self.finish();
        self.push_err("invalid line: expected KEY=VALUE", (start, end));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lossless_trip() {
        let srcs = [
            "# top comment\n\nFOO=bar\n",
            "FOO = bar baz\nQUX  =  quux",
            "A=1\r\nB = 2\r\n",
            "KEY=value # inline\n",
            "KEY=\"two words\" $X\n",
            "KEY=\n",
            "KEY=   \n",
            "garbage line\n",
            "=starts_with_eq\n",
            "   \n\t\n",
            " KEY = spaced\n",
            "unterminated",
            "A=1",
        ];

        for src in srcs {
            let p = parse(src);
            assert_eq!(p.root.to_string(), src, "fail for {src:?}")
        }
    }
}