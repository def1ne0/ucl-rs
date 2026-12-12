use rowan::ast::AstNode;
use ucl_syntax::env::{token_span, EnvSyntax, EnvValue};
use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::core::{Edit, Fix};
use crate::env_rules::file::file;

pub struct TrailingWhitespace;

impl TrailingWhitespace {
    const ID: &'static str = "ENV009";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "trailing whitespace";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for TrailingWhitespace {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn lang(&self) -> Lang {
        Self::LANG
    }

    fn desc(&self) -> &'static str {
        Self::DESC
    }

    fn severity(&self) -> Severity {
        Self::SEVERITY
    }

    fn check(&self, input: &LintInput) -> Vec<Diag> {
        let Some(file) = file(input) else { return vec![]; };
        let mut diags = Vec::new();

        for line in file.syntax().children() {
            let Some(mut ws) = line.last_token() else { continue; };

            if ws.kind() == EnvSyntax::T_NEWLINE {
                match ws.prev_token() {
                    Some(prev) => ws = prev,
                    None => continue,
                }
            }

            if ws.kind() != EnvSyntax::T_WHITESPACE {
                continue;
            }

            let owned_by_env003 = ws
                .parent()
                .map(|p|{
                    p.kind() ==
                        EnvSyntax::N_VALUE &&
                        EnvValue::cast(p).map(|v| v.is_ws_only()).unwrap_or(false)
                })
                .unwrap_or(false);

            if owned_by_env003 {
                continue;
            }

            let span = token_span(&ws);
            let mut d = Diag::new(
                Self::ID,
                Self::SEVERITY,
                Self::DESC,
            );
            d.span = Some(span);
            d.label = Some("trailing whitespace".into());
            d.fix = Some(Fix::new("trim trailing whitespace", [Edit::delete(span)].into_iter()));
            diags.push(d);
        }

        diags
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids, fixed};

    #[test]
    fn env009_trailing_whitespace_fix() {
        assert_eq!(ids("A=1   \n"), ["ENV009"]);
        assert_eq!(fixed("A=1   \n"), "A=1\n");
        assert_eq!(fixed("   \nA=1\n"), "\nA=1\n");
        assert!(!ids("A=1\n").contains(&"ENV009"));
        let got = ids("KEY=   \n");
        assert!(got.contains(&"ENV003"));
        assert!(!got.contains(&"ENV009"));
    }
}