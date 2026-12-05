//! `.env` lexer
//!
//! Grammar (line-oriented):
//!
//! ```text
//! file   := line*
//! line   := blank | comment | entry | error-line
//! entry  := ws* key ws* '=' value? inline-comment? newline?
//! value  := any tokens except newline / comment
//! ```

use logos::{Logos};

#[derive(Logos, Copy, Clone, PartialOrd, PartialEq, Debug)]
pub enum EnvToken {
    Error,

    /// `# ...` up to end of line. The explicit priority wins the
    /// equal-length tie with `Word` (e.g. `KEY=#c`), so a `#` at a
    /// token boundary always starts a comment.
    // `*`matches any number of characters outside the set below:
    // `\r` a carriage return (ASCII 13)
    // `\n` a line-feed (newline) character (ASCII 10)
    #[regex(r"#[^\r\n]*", priority = 3, allow_greedy = true)]
    Comment,

    /// Run of spaces / tabs.
    // `+` matches at least one character from the set below:
    // ` ` the literal ` `
    // `\t` a tab character (ASCII 9)
    #[regex(r"[ \t]+")]
    Whitespace,

    /// `\n` or `\r\n`; the token text tells them apart (CRLF rule).
    // 1st Alternative: `\r\n`
    // 2nd Alternative: `\n`
    #[regex(r"\r\n|\n")]
    Newline,

    /// The `=` separator
    #[regex(r"=")]
    Eq,

    /// Any run of non-whitespace, non-`=` character
    // `+` matches at least one character outside the set below:
    // `\s` any whitespace character
    // `=` the literal `=`
    #[regex(r"[^\s=]+")]
    Word,
}

#[derive(Copy, Clone)]
pub struct LexTok {
    pub kind: EnvToken,
    pub span: (usize, usize),
}

pub fn lex(src: &str) -> Vec<LexTok> {
    let mut lexer = EnvToken::lexer(src);
    let mut tokens = Vec::new();

    while let Some(result) = lexer.next() {
        let token = result.unwrap_or(EnvToken::Error);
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
    use super::*;

    fn kinds(src: &str) -> Vec<EnvToken> {
        lex(src).into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn token_stream_basic_1() {
        assert_eq!(
            kinds(r"
# Hello
Foo=bar #lowkey
's'     
      "),
            vec![
                EnvToken::Newline,
                EnvToken::Comment,
                EnvToken::Newline,
                EnvToken::Word,
                EnvToken::Eq,
                EnvToken::Word,
                EnvToken::Whitespace,
                EnvToken::Comment,
                EnvToken::Newline,
                EnvToken::Word,
                EnvToken::Whitespace,
                EnvToken::Newline,
                EnvToken::Whitespace
            ]
        );
    }

    #[test]
    fn token_stream_basic_2() {
        assert_eq!(
            kinds("# comment\nFOO=bar\n"),
            vec![
                EnvToken::Comment,
                EnvToken::Newline,
                EnvToken::Word,
                EnvToken::Eq,
                EnvToken::Word,
                EnvToken::Newline,
            ]
        );
    }
}
