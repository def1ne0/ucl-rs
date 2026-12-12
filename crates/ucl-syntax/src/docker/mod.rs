mod typed_ast;
mod lexer;
mod syntax_kinds;
mod parser;

pub use parser::{DockerParse, parse_dockerfile};
pub use typed_ast::{DockerFile, Instr, InstrKind, InstrValue};
pub use syntax_kinds::{DockerSyntax, DockerSyntaxToken, DockerSyntaxNode, DockerLang, token_span};