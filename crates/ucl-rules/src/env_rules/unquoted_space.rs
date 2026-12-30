use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::core::{Edit, Fix};
use crate::env_rules::file::file;

pub struct UnquotedSpace;

impl UnquotedSpace {
    const ID: &'static str = "ENV008";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "unquoted value containing whitespace";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for UnquotedSpace {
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
                if e.inline_comment().is_some() {
                    return None;
                }

                let value = e.value()?;
                let text = value.text();
                let t = text.trim();

                if t.is_empty() || t.starts_with('"') || t.starts_with('\'') {
                    return None;
                }

                if !t.contains(' ') && !t.contains('\t') {
                    return None;
                }

                let key = e.key_token().map(|k| k.text().to_string()).unwrap_or_default();
                let span = value.trimmed_span()?;

                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    format!("unquoted value with whitespace in `{key}`"),
                );
                d.span = Some(span);
                d.label = Some("value contains whitespace".into());
                d.help = Some(format!(
                    "quote the value to keep the whitespace exactly: `{key}=\"{t}\"`"
                ));

                // wrapping is only safe when the value has no double quotes
                if !t.contains('"') {
                    d.fix = Some(Fix::new(
                        "wrap value in double quotes",
                        [
                            Edit::insert(span.0, "\""),
                            Edit::insert(span.1, "\""),
                        ].into_iter()
                    ))
                }

                Some(d)
            });

        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{fixed, ids};

    #[test]
    fn env008_unquoted_space_fix() {
        assert_eq!(ids("A=hello world\n"), ["ENV008"]);
        assert_eq!(fixed("A=hello world\n"), "A=\"hello world\"\n");
        assert!(!ids("A=\"two words\"\n").contains(&"ENV008"));
        assert!(!ids("A=plain\n").contains(&"ENV008"));
        assert!(!ids("A=hello # world\n").contains(&"ENV008"));
    }
}