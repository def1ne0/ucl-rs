use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::env_rules::file::file;

pub struct DollarInterpolation;

impl DollarInterpolation {
    const ID: &'static str = "ENV010";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "possible unintended `$` interpolation";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for DollarInterpolation {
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
                let value = e.value()?;
                let text = value.text();
                let t = text.trim();

                // single quotes mean a literal string in compose's env file
                if t.is_empty() || t.starts_with('\'') || !t.contains('$') {
                    return None;
                }

                let key = e.key_token().map(|k| k.text().to_string()).unwrap_or_default();

                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    format!("possible unintended interpolation in `{key}"),
                );
                d.span = value.trimmed_span();
                d.label = Some("value contains `$`".into());
                d.help = Some(
                    "docker compose substitutes $VAR / ${VAR} from the environment when \
                     reading .env; use single quotes (literal) if \
                     the dollar sign is literal"
                        .into()
                );

                Some(d)

            });
        
        diags.extend(new_diags)
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::ids;

    #[test]
    fn env010_dollar() {
        assert_eq!(ids("A=$HOME\n"), ["ENV010"]);
        assert_eq!(ids("A=${VAR}x\n"), ["ENV010"]);
        assert!(!ids("A='$HOME'\n").contains(&"ENV010"));
        assert!(!ids("A=plain\n").contains(&"ENV010"));
    }
}