use logos::{Logos};

/// Lexer-level token shapes for Dockerfiles
#[derive(Logos, Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub enum DockerToken {
    /// Unmatched input, consumed as a single character and kept in the CST
    Error,

    /// `# ...` up to end of line
    #[regex(r"#[^\r\n]*", priority = 3, allow_greedy = true)]
    Comment,

    /// Run of spaces / tabs
    #[regex(r"[ \t]+")]
    Whitespace,

    /// `\` + optional spaces + newline: a line continuation
    // `*` matches any number of characters from the set below:
    // ` ` the literal   (3210 / 408 / 2016)
    // \t
    // a tab character (ASCII 9)
    // optionally matches a carriage return (ASCII 13)
    // `\n` a line-feed (newline) character (ASCII 10)
    #[regex(r"\\[ \t]*\r?\n")]
    LineCont,

    /// `\n` or `\r\n` — a real line terminator
    #[regex(r"\r\n|\n")]
    Newline,

    /// Any run of non-whitespace, non-backslash characters
    // `+` matches at least one character outside the set below:
    // `\s` any whitespace character
    // `=` the literal = (6110 / 758 / 3D16)
    // `\\` the literal \ (9210 / 1348 / 5C16)
    #[regex(r"[^\s=\\]+")]
    Word
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct LexTok {
    pub kind: DockerToken,
    pub span: (usize, usize),
}

pub fn lex(src: &str) -> Vec<LexTok> {
    let mut lexer = DockerToken::lexer(src);
    let mut tokens = Vec::new();

    while let Some(result) = lexer.next() {
        let token = result.unwrap_or(DockerToken::Error);
        let span = lexer.span();
        tokens.push(LexTok {
            kind: token,
            span: (span.start, span.end),
        });
    }

    tokens
}

#[cfg(test)]
mod tests {
    use crate::docker::lexer::{lex, DockerToken, LexTok};

    fn kinds(src: &str) -> Vec<DockerToken> {
        lex(src).iter().map(|t| t.kind).collect()
    }

    #[test]
    fn line_cont_token() {
        assert_eq!(
            kinds("RUN a \\\n && b\n"),
            vec![
                DockerToken::Word,      // RUN
                DockerToken::Whitespace,
                DockerToken::Word,      // a
                DockerToken::Whitespace,
                DockerToken::LineCont,  // "\\\n"
                DockerToken::Whitespace,
                DockerToken::Word,      // &&
                DockerToken::Whitespace,
                DockerToken::Word,      // b
                DockerToken::Newline,
            ]
        );
    }

    #[test]
    fn hash_in_word_is_not_comment() {
        assert_eq!(
            kinds("RUN echo a#b\n"),
            vec![
                DockerToken::Word,
                DockerToken::Whitespace,
                DockerToken::Word,
                DockerToken::Whitespace,
                DockerToken::Word,
                DockerToken::Newline,
            ]
        );
        assert_eq!(
            kinds("RUN echo #hi\n"),
            vec![
                DockerToken::Word,
                DockerToken::Whitespace,
                DockerToken::Word,
                DockerToken::Whitespace,
                DockerToken::Comment,
                DockerToken::Newline,
            ]
        );
    }
}
