use rowan::ast::AstNode;
use ucl_syntax::env::EnvValue;
use crate::core::{Diag, Lang, Severity};
use crate::env_rules::file::file;
use crate::rule::{LintInput, Rule};
use crate::util::{is_secret_key_name, is_secret_shaped};

pub struct SecretValue;

impl SecretValue {
    const ID: &'static str = "ENV001";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "detects plaintext secrets in values";
    const SEVERITY: Severity = Severity::Error;
}

impl Rule for SecretValue {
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

    fn check(&self, input: &LintInput, diags: &mut impl Extend<Diag>) {
        let Some(file) = file(input) else { return; };

        let new_diags = file.entries()
            .filter_map(|e| {
                let key_tok = e.key_token()?;
                let env_value = e.value()?;
                let key = key_tok.text();
                let value = env_value.text();
                let value_trimmed = value.trim();

                if value_trimmed.is_empty() {
                    return None;
                }

                let hit = is_secret_shaped(value_trimmed) || (value_trimmed.len() >= 6 && is_secret_key_name(key));

                hit.then(|| {
                    let mut d = Diag::new(
                        Self::ID,
                        Self::SEVERITY,
                        format!("possible plaintext secret in `{key}`"),
                    );

                    d.span = env_value.trimmed_span().or_else(|| Some(crate_diag_span(&env_value)));
                    d.label = Some("secret value".into());
                    d.help = Some(
                        "`.env` files are usually committed to version control; move the \
                         secret to a secret manager or inject it at deploy time"
                            .into()
                    );

                    d
                })
            });
        
        diags.extend(new_diags);
    }
}

fn crate_diag_span(value: &EnvValue) -> (usize, usize) {
    let r = value.syntax().text_range();
    (usize::from(r.start()), usize::from(r.end()))
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids};

    #[test]
    fn env001_secret_by_name_and_shape() {
        assert_eq!(ids("API_KEY=AKIAIOSFODNN7EXAMPLE\n"), ["ENV001"]);
        assert_eq!(ids("MY_PASSWORD=hunter2\n"), ["ENV001"]);
        assert_eq!(ids("GITHUB_TOKEN=ghp_012345678901234567890123456789012345\n"), ["ENV001"]);
        assert!(!ids("LOG_LEVEL=debug\n").contains(&"ENV001"));
        assert!(!ids("DATABASE_URL=postgres://localhost/app\n").contains(&"ENV001"));
    }
}