use rowan::ast::{AstNode};
use ucl_syntax::docker::DockerFile;
use ucl_syntax::env::EnvFile;
use crate::core::{Diag, Lang};
use crate::rule::{AnyRule, LintInput, Rule, Tree};

pub fn lint_source<'a>(lang: Lang, src: &str, rules: impl IntoIterator<Item = &'a AnyRule>) -> Vec<Diag> {
    let mut diags = Vec::new();

    match lang {
        Lang::Env => {
            let parsed = ucl_syntax::env::parse_env(src);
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
            let parsed = ucl_syntax::docker::parse_dockerfile(src);
            let file = DockerFile::cast(parsed.root).expect("dockerfile parse root");
            let input = LintInput { src, tree: Tree::Docker(&file) };

            for rule in rules {
                if matches!(rule.lang(), Lang::Docker) {
                    diags.extend(rule.check(&input));
                }
            }

            diags.extend(parsed.errors.iter().map(Diag::parse_err));
        }
    }
    diags.sort_by_key(|d| d.span.map(|s| s.0).unwrap_or(0));
    diags
}