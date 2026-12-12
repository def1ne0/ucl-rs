use rowan::{Language, SyntaxKind as RawSyntaxKind, SyntaxNode, SyntaxToken};
use crate::docker::lexer::DockerToken;

#[allow(non_camel_case_types)]
#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
#[repr(u16)]
pub enum DockerSyntax {
    // tokens
    T_WHITESPACE = 0,
    T_NEWLINE = 1,
    T_COMMENT = 2,
    T_WORD = 3,
    T_LINE_CONT = 4,
    T_ERROR = 5,

    // nodes
    N_DOCKER_FILE = 100,
    N_BLANK_LINE = 101,
    N_COMMENT_LINE = 102,
    N_VALUE = 103,
    N_ERROR_LINE = 104,
    N_INSTR_FROM = 110,
    N_INSTR_RUN = 111,
    N_INSTR_CMD = 112,
    N_INSTR_LABEL = 113,
    N_INSTR_MAINTAINER = 114,
    N_INSTR_EXPOSE = 115,
    N_INSTR_ENV = 116,
    N_INSTR_ADD = 117,
    N_INSTR_COPY = 118,
    N_INSTR_ENTRYPOINT = 119,
    N_INSTR_VOLUME = 120,
    N_INSTR_USER = 121,
    N_INSTR_WORKDIR = 122,
    N_INSTR_ARG = 123,
    N_INSTR_ONBUILD = 124,
    N_INSTR_STOPSIGNAL = 125,
    N_INSTR_HEALTHCHECK = 126,
    N_INSTR_SHELL = 127,
}

impl DockerSyntax {
    pub const ALL: &'static [DockerSyntax] = &[
        DockerSyntax::T_WHITESPACE,
        DockerSyntax::T_NEWLINE,
        DockerSyntax::T_COMMENT,
        DockerSyntax::T_WORD,
        DockerSyntax::T_LINE_CONT,
        DockerSyntax::T_ERROR,
        DockerSyntax::N_DOCKER_FILE,
        DockerSyntax::N_BLANK_LINE,
        DockerSyntax::N_COMMENT_LINE,
        DockerSyntax::N_VALUE,
        DockerSyntax::N_ERROR_LINE,
        DockerSyntax::N_INSTR_FROM,
        DockerSyntax::N_INSTR_RUN,
        DockerSyntax::N_INSTR_CMD,
        DockerSyntax::N_INSTR_LABEL,
        DockerSyntax::N_INSTR_MAINTAINER,
        DockerSyntax::N_INSTR_EXPOSE,
        DockerSyntax::N_INSTR_ENV,
        DockerSyntax::N_INSTR_ADD,
        DockerSyntax::N_INSTR_COPY,
        DockerSyntax::N_INSTR_ENTRYPOINT,
        DockerSyntax::N_INSTR_VOLUME,
        DockerSyntax::N_INSTR_USER,
        DockerSyntax::N_INSTR_WORKDIR,
        DockerSyntax::N_INSTR_ARG,
        DockerSyntax::N_INSTR_ONBUILD,
        DockerSyntax::N_INSTR_STOPSIGNAL,
        DockerSyntax::N_INSTR_HEALTHCHECK,
        DockerSyntax::N_INSTR_SHELL,
    ];

    pub fn from_u16(raw: u16) -> DockerSyntax{
        match raw {
            0 => DockerSyntax::T_WHITESPACE,
            1 => DockerSyntax::T_NEWLINE,
            2 => DockerSyntax::T_COMMENT,
            3 => DockerSyntax::T_WORD,
            4 => DockerSyntax::T_LINE_CONT,
            5 => DockerSyntax::T_ERROR,
            100 => DockerSyntax::N_DOCKER_FILE,
            101 => DockerSyntax::N_BLANK_LINE,
            102 => DockerSyntax::N_COMMENT_LINE,
            103 => DockerSyntax::N_VALUE,
            104 => DockerSyntax::N_ERROR_LINE,
            110 => DockerSyntax::N_INSTR_FROM,
            111 => DockerSyntax::N_INSTR_RUN,
            112 => DockerSyntax::N_INSTR_CMD,
            113 => DockerSyntax::N_INSTR_LABEL,
            114 => DockerSyntax::N_INSTR_MAINTAINER,
            115 => DockerSyntax::N_INSTR_EXPOSE,
            116 => DockerSyntax::N_INSTR_ENV,
            117 => DockerSyntax::N_INSTR_ADD,
            118 => DockerSyntax::N_INSTR_COPY,
            119 => DockerSyntax::N_INSTR_ENTRYPOINT,
            120 => DockerSyntax::N_INSTR_VOLUME,
            121 => DockerSyntax::N_INSTR_USER,
            122 => DockerSyntax::N_INSTR_WORKDIR,
            123 => DockerSyntax::N_INSTR_ARG,
            124 => DockerSyntax::N_INSTR_ONBUILD,
            125 => DockerSyntax::N_INSTR_STOPSIGNAL,
            126 => DockerSyntax::N_INSTR_HEALTHCHECK,
            127 => DockerSyntax::N_INSTR_SHELL,
            _other => unreachable!("unknown DockerSyntax kind: {_other}"),
        }
    }
}

impl From<DockerToken> for DockerSyntax {
    fn from(value: DockerToken) -> Self {
        match value {
            DockerToken::Whitespace => DockerSyntax::T_WHITESPACE,
            DockerToken::Newline => DockerSyntax::T_NEWLINE,
            DockerToken::Comment => DockerSyntax::T_COMMENT,
            DockerToken::Word => DockerSyntax::T_WORD,
            DockerToken::LineCont => DockerSyntax::T_LINE_CONT,
            DockerToken::Error => DockerSyntax::T_ERROR,
        }
    }
}

#[derive(Copy, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Clone)]
pub enum DockerLang {}

impl Language for DockerLang {
    type Kind = DockerSyntax;

    fn kind_from_raw(raw: RawSyntaxKind) -> Self::Kind {
        DockerSyntax::from_u16(raw.0)
    }

    fn kind_to_raw(kind: Self::Kind) -> RawSyntaxKind {
        RawSyntaxKind(kind as u16)
    }
}

pub type DockerSyntaxNode = SyntaxNode<DockerLang>;
pub type DockerSyntaxToken = SyntaxToken<DockerLang>;

pub fn token_span(token: &DockerSyntaxToken) -> (usize, usize) {
    let r = token.text_range();

    (usize::from(r.start()), usize::from(r.end()))
}

pub fn keyword_kind(keyword: &str) -> Option<DockerSyntax> {
    let upper = keyword.to_ascii_uppercase();
    Some(match upper.as_str() {
        "FROM" => DockerSyntax::N_INSTR_FROM,
        "RUN" => DockerSyntax::N_INSTR_RUN,
        "CMD" => DockerSyntax::N_INSTR_CMD,
        "LABEL" => DockerSyntax::N_INSTR_LABEL,
        "MAINTAINER" => DockerSyntax::N_INSTR_MAINTAINER,
        "EXPOSE" => DockerSyntax::N_INSTR_EXPOSE,
        "ENV" => DockerSyntax::N_INSTR_ENV,
        "ADD" => DockerSyntax::N_INSTR_ADD,
        "COPY" => DockerSyntax::N_INSTR_COPY,
        "ENTRYPOINT" => DockerSyntax::N_INSTR_ENTRYPOINT,
        "VOLUME" => DockerSyntax::N_INSTR_VOLUME,
        "USER" => DockerSyntax::N_INSTR_USER,
        "WORKDIR" => DockerSyntax::N_INSTR_WORKDIR,
        "ARG" => DockerSyntax::N_INSTR_ARG,
        "ONBUILD" => DockerSyntax::N_INSTR_ONBUILD,
        "STOPSIGNAL" => DockerSyntax::N_INSTR_STOPSIGNAL,
        "HEALTHCHECK" => DockerSyntax::N_INSTR_HEALTHCHECK,
        "SHELL" => DockerSyntax::N_INSTR_SHELL,
        _ => return None,
    })
}
