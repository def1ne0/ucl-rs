mod lexer;
mod syntax_kinds;
mod parser;
mod typed_ast;

pub use parser::{EnvParse, parse_env};
pub use typed_ast::{EnvEntry, EnvFile, EnvValue};
pub use syntax_kinds::{EnvSyntax, EnvSyntaxNode, EnvSyntaxToken, token_span};