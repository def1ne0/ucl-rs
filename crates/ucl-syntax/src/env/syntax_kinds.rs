use rowan::{Language, SyntaxKind as RawSyntaxKind, SyntaxNode, SyntaxToken,
            ast::AstNode
};
use crate::env::lexer::{EnvToken};

#[allow(non_camel_case_types)]
#[repr(u16)]
#[derive(Copy, Clone, Debug, Hash, Ord, Eq, PartialEq, PartialOrd)]
pub enum EnvSyntax {
    // tokens
    T_WHITESPACE = 0,
    T_NEWLINE = 1,
    T_COMMENT = 2,
    T_EQ = 3,
    T_WORD = 4,
    T_ERROR = 5,

    // nodes
    N_ENV_FILE = 100,
    N_BLANK_LINE = 101,
    N_COMMENT_LINE = 102,
    N_ENTRY = 103,
    N_VALUE = 104,
    N_ERROR_LINE = 105,
}

impl EnvSyntax {
    pub const ALL: &'static [EnvSyntax] = &[
        EnvSyntax::T_WHITESPACE,
        EnvSyntax::T_NEWLINE,
        EnvSyntax::T_COMMENT,
        EnvSyntax::T_EQ,
        EnvSyntax::T_WORD,
        EnvSyntax::T_ERROR,
        EnvSyntax::N_ENV_FILE,
        EnvSyntax::N_BLANK_LINE,
        EnvSyntax::N_COMMENT_LINE,
        EnvSyntax::N_ENTRY,
        EnvSyntax::N_VALUE,
        EnvSyntax::N_ERROR_LINE,
    ];

    pub fn from_u16(raw: u16) -> EnvSyntax {
        match raw {
            0 => EnvSyntax::T_WHITESPACE,
            1 => EnvSyntax::T_NEWLINE,
            2 => EnvSyntax::T_COMMENT,
            3 => EnvSyntax::T_EQ,
            4 => EnvSyntax::T_WORD,
            5 => EnvSyntax::T_ERROR,
            100 => EnvSyntax::N_ENV_FILE,
            101 => EnvSyntax::N_BLANK_LINE,
            102 => EnvSyntax::N_COMMENT_LINE,
            103 => EnvSyntax::N_ENTRY,
            104 => EnvSyntax::N_VALUE,
            105 => EnvSyntax::N_ERROR_LINE,
            _other => unreachable!("unknown EnvSyntax kind: {_other}"),
        }
    }
}

impl From<EnvToken> for EnvSyntax {
    fn from(value: EnvToken) -> Self {
        match value {
            EnvToken::Whitespace => EnvSyntax::T_WHITESPACE,
            EnvToken::Newline => EnvSyntax::T_NEWLINE,
            EnvToken::Comment => EnvSyntax::T_COMMENT,
            EnvToken::Eq => EnvSyntax::T_EQ,
            EnvToken::Word => EnvSyntax::T_WORD,
            EnvToken::Error => EnvSyntax::T_ERROR,
        }
    }
}

#[derive(Copy, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Clone)]
pub enum EnvLang {}

impl Language for EnvLang {
    type Kind = EnvSyntax;

    fn kind_from_raw(raw: RawSyntaxKind) -> EnvSyntax {
        EnvSyntax::from_u16(raw.0)
    }

    fn kind_to_raw(kind: EnvSyntax) -> RawSyntaxKind {
        RawSyntaxKind(kind as u16)
    }
}

pub type EnvSyntaxNode = SyntaxNode<EnvLang>;
pub type EnvSyntaxToken = SyntaxToken<EnvLang>;

pub fn span_of(syntax: &impl AstNode<Language = EnvLang>) -> (usize, usize) {
    let r = syntax.syntax().text_range();
    (usize::from(r.start()), usize::from(r.end()))
}

pub fn token_span(token: &EnvSyntaxToken) -> (usize, usize) {
    let r = token.text_range();
    (usize::from(r.start()), usize::from(r.end()))
}

#[cfg(test)]
mod tests {

}