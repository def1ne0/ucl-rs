use std::collections::HashMap;
use ucl_syntax::env::token_span;
use crate::core::{Diag, Lang, Severity};
use crate::env_rules::file::file;
use crate::rule::{LintInput, Rule};
use crate::util::line_of;

pub struct DuplicateKey;

impl DuplicateKey {
    const ID: &'static str = "ENV002";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "duplicate keys (last one wins silently)";
    const SEVERITY: Severity = Severity::Error;
}

impl Rule for DuplicateKey {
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
        let Some(file) = file(input) else { return vec![] };
        let mut first = HashMap::new();
        let mut diags = Vec::new();

        for e in file.entries() {
            let Some(key_tok) = e.key_token() else { continue; };
            let key = key_tok.text();
            let span = token_span(&key_tok);
            let name = key.to_ascii_lowercase();

            match first.get(&name) {
                Some(&line) => {
                    let mut d = Diag::new(
                        Self::ID,
                        Self::SEVERITY,
                        format!("duplicated key `{key}` (first defined on line {line})")
                    );

                    d.span = Some(span);
                    d.label = Some("duplicate key".into());
                    d.help = Some(
                        "in most dotenv implementations the later definition silently \
                         overrides the earlier one; remove or rename the duplicate"
                            .into(),
                    );
                    diags.push(d);
                }
                None => {
                    first.insert(name, line_of(input.src, span.0));
                }
            }
        }

        diags
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids, diags};

    #[test]
    fn env002_duplicates() {
        assert_eq!(ids("A=1\nA=2\n"), ["ENV002"]);
        let got = ids("A=1\na=2\n");
        assert!(got.contains(&"ENV002"));
        assert!(!ids("A=1\nB=2\n").contains(&"ENV002"));
        let d = diags("A=1\nA=2\n").remove(0);
        assert!(d.msg.contains("line 1"));
    }
}