use rowan::ast::{AstNode};
use ucl_syntax::EnvFile;
use crate::core::{Diag, Lang};
use crate::rule::{LintInput, Rule, Tree};

// TODO: lint dockerfiles
pub fn lint_source(lang: Lang, src: &str, rules: &[Box<dyn Rule>]) -> Vec<Diag> {
    let mut diags = Vec::new();

    match lang {
        Lang::Env => {
            let parsed = ucl_syntax::env::parse(src);
            let file = EnvFile::cast(parsed.root).expect("env parse root");
            let input = LintInput { src, tree: Tree::Env(&file) };

            for rule in rules {
                if matches!(rule.lang(), Lang::Env) {
                    diags.extend(rule.check(&input));
                }
            }

            diags.extend(parsed.errors.iter().map(Diag::parse_err));
        }
        Lang::Docker => {
            todo!()
        }
    }
    diags.sort_by_key(|d| d.span.map(|s| s.0).unwrap_or(0));
    diags
}