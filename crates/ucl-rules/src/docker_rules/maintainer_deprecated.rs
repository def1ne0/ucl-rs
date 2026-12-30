use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file};
use ucl_syntax::docker::{token_span, InstrKind};
pub struct MaintainerDeprecated;

impl MaintainerDeprecated {
    const ID: &'static str = "DOCK007";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "MAINTAINER is deprecated, use LABEL";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for MaintainerDeprecated {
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
        let new_diags = file.instructions_of(InstrKind::Maintainer)
            .filter_map(|instr| {
                let value_text = instr.value().map(|v| v.flat_text()).unwrap_or_default();
                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    "MAINTAINER is deprecated",
                );
                d.span = instr.keyword_token().map(|k| token_span(&k));
                d.label = Some("deprecated instruction".into());
                d.help = Some("use LABEL instead: `LABEL maintainer=\"...\"`".into());
                let span = instr.span();
                let replacement =
                    format!("LABEL maintainer=\"{}\"", value_text.replace('"', "\\\""));
                d.fix = Some(Fix::new(
                    "rewrite as LABEL",
                    [Edit::replace(span, replacement)].into_iter(),
                ));
                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;
    #[test]
    fn dock007_maintainer() {
        assert!(ids("MAINTAINER John Doe <j@example.com>\n").contains(&"DOCK007"));
        assert_eq!(
            fixed("MAINTAINER John Doe <j@example.com>\n"),
            "LABEL maintainer=\"John Doe <j@example.com>\"\n"
        );

        assert_eq!(
            fixed("MAINTAINER a \"quoted\" name\n"),
            "LABEL maintainer=\"a \\\"quoted\\\" name\"\n"
        );
    }
}

