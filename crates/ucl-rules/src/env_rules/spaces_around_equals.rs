use ucl_syntax::env::{token_span, EnvSyntax};
use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::env_rules::file::file;
use crate::rule::{LintInput, Rule};

pub struct SpacesAroundEquals;

impl SpacesAroundEquals {
    const ID: &'static str = "ENV003";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "unnecessary whitespace around `=`";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for SpacesAroundEquals {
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
                let mut edits = Vec::new();

                if let Some(ws) = e.ws_before_eq() {
                    edits.push(Edit::delete(token_span(&ws)));
                }

                if let Some(value) = e.value() {
                    if let Some(first) = value.tokens().next() {
                        if first.kind() == EnvSyntax::T_WHITESPACE {
                            edits.push(Edit::delete(token_span(&first)));
                        }
                    }
                }

                 (!edits.is_empty()).then_some({
                    let mut d = Diag::new(
                        Self::ID,
                        Self::SEVERITY,
                        "unnecessary whitespace around `=`"
                    );

                    d.span = e.eq_token().map(|eq| token_span(&eq));
                    d.label = Some("spaces around `=`".into());
                    d.help = Some(
                        "strict dotenv parsers reject `KEY = value`; the fix rewrites it as \
                        `KEY=value`"
                            .into(),
                    );
                    d.fix = Some(Fix::new("remove spaces around `=`", edits.into_iter()));
                    d
                 })

            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids, fixed};

    #[test]
    fn env003_spaces_around_eq_fix() {
        assert_eq!(ids("FOO = bar\n"), ["ENV003"]);
        assert_eq!(fixed("FOO = bar\n"), "FOO=bar\n");
        assert_eq!(fixed("KEY=  value\n"), "KEY=value\n");
        assert!(!ids("FOO=bar\n").contains(&"ENV003"));
    }
}