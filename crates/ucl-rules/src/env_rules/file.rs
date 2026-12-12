use ucl_syntax::env::EnvFile;
use crate::rule::{LintInput, Tree};

pub fn file<'a>(input: &'a LintInput) -> Option<&'a EnvFile> {
    match &input.tree {
        Tree::Env(f) => Some(f),
        _ => None,
    }
}
