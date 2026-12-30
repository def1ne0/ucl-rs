use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file};
use ucl_syntax::docker::{InstrKind};
pub struct MissingHealthcheck;

impl MissingHealthcheck {
    const ID: &'static str = "DOCK009";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "no HEALTHCHECK instruction";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for MissingHealthcheck {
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

        if file.instructions().any(|i| i.kind() == Some(InstrKind::Healthcheck)) {
            return;
        }
        let mut d = Diag::new(
            Self::ID,
            Self::SEVERITY,
            "no HEALTHCHECK instruction",
        );
        d.help = Some(
            "add a HEALTHCHECK (e.g. `HEALTHCHECK CMD curl -f http://localhost/health || \
             exit 1`) so orchestrators can restart unhealthy containers"
                .into(),
        );

        diags.extend([d]);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;
    #[test]
    fn dock009_missing_healthcheck() {
        assert!(ids("FROM alpine:3.20\n").contains(&"DOCK009"));
        assert!(!ids("FROM alpine:3.20\nHEALTHCHECK CMD true\n").contains(&"DOCK009"));
    }
}