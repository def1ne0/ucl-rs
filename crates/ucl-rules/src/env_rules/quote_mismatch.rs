use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::env_rules::file::file;

pub struct QuoteMismatch;

impl QuoteMismatch {
    const ID: &'static str = "ENV006";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "unbalanced quotes";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for QuoteMismatch {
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

                if t.is_empty() {
                    return None;
                }
                let key = e.key_token().map(|k| k.text().to_string()).unwrap_or_default();
                let first = t.chars().next().unwrap_or(' ');
                let last = t.chars().next_back().unwrap_or(' ');
                let is_quote = |c: char| -> bool { c == '"' || c == '\'' };
                let char_count = t.chars().count();

                let problem = if is_quote(first) && first == last && char_count >= 2 {
                    None
                } else if is_quote(first) {
                    Some(format!("value starts with `{first}` but does not end with it"))
                } else if t.contains('"') || t.contains('\'') {
                    Some("stray quote inside an unquoted value".to_string())
                } else {
                    None
                }?;

                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    format!("unbalanced quotes in value of `{key}`: {problem}"),
                );
                d.span = value.trimmed_span();
                d.label = Some("quote mismatch".into());
                d.help = Some(
                    "only a matching pair of quotes is treated as quoting by dotenv \
                     parsers; fix the quotes or drop them"
                        .into(),
                );

                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::ids;

    #[test]
    fn env006_quotes() {
        assert_eq!(ids("A=\"value'\n"), ["ENV006"]);
        assert_eq!(ids("A=quoted\"\n"), ["ENV006"]);
        assert!(!ids("A=\"value\"\n").contains(&"ENV006"));
        assert!(!ids("A='value'\n").contains(&"ENV006"));
        assert!(!ids("A=plain\n").contains(&"ENV006"));
    }
}