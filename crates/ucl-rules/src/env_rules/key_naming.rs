use ucl_syntax::env::token_span;
use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::env_rules::file::file;

pub struct KeyNaming;

impl KeyNaming {
    const ID: &'static str = "ENV005";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "key not UPPER_SNAKE_CASE";
    const SEVERITY: Severity = Severity::Warning;
}

fn is_correct_upper_snake(name: &str) -> bool {
    name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        && name.bytes().any(|b| b.is_ascii_uppercase())
}

impl Rule for KeyNaming {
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
                let key = key_tok.text();

                if is_correct_upper_snake(key) {
                    return None;
                }

                let suggestion: String = key
                    .to_ascii_uppercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
                    .collect();

                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    format!("key `{key}` is not UPPER_SNAKE_CASE"),
                );

                d.span = Some(token_span(&key_tok));
                d.label = Some("non-conventional key".into());
                d.help = Some(format!(
                    "conventional form: `{suggestion}`; renames are semantic — update every \
                     consumer, keys are case-sensitive in most implementations"
                ));

                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::ids;

    #[test]
    fn env005_key_naming() {
        assert_eq!(ids("my-key=1\n"), ["ENV005"]);
        assert_eq!(ids("apikey=1\n"), ["ENV005"]);
        assert!(!ids("MY_KEY=1\n").contains(&"ENV005"));
        assert!(!ids("MY_KEY2=1\n").contains(&"ENV005"));
    }
}