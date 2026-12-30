use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file};
use ucl_syntax::docker::{token_span, InstrKind};
pub struct MissingUser;

impl MissingUser {
    const ID: &'static str = "DOCK006";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "the final build stage runs as root";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for MissingUser {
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
        let Some(file) = file(input) else { return };
        let instrs = file.instructions().collect::<Vec<_>>();
        let Some(last_from) = instrs.iter().rposition(|i| i.kind() == Some(InstrKind::From)) else {
            return; // no stages at all — a syntax problem already
        };
        let has_user = instrs[last_from..]
            .iter()
            .any(|i| i.kind() == Some(InstrKind::User));
        if has_user {
            return;
        }
        let from = &instrs[last_from];
        let mut d = Diag::new(
            Self::ID,
            Self::SEVERITY,
            "no USER instruction in the final build stage",
        );
        d.span = from.keyword_token().map(|k| token_span(&k));
        d.label = Some("final stage starts here".into());
        d.help = Some(
            "without USER the container runs as root; create a dedicated user and switch \
             to it before ENTRYPOINT/CMD, e.g. `USER 1000:1000`"
                .into(),
        );
        
        diags.extend([d]);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;

    #[test]
    fn dock006_missing_user() {
        assert!(ids("FROM alpine:3.20\nRUN echo hi\n").contains(&"DOCK006"));
        assert!(!ids("FROM alpine:3.20\nUSER app\nRUN echo hi\n").contains(&"DOCK006"));

        assert!(!ids("FROM golang:1.22 AS build\nUSER root\nFROM alpine:3.20\nUSER nobody\n").contains(&"DOCK006"));
        assert!(ids("FROM golang:1.22 AS build\nUSER root\nFROM alpine:3.20\n").contains(&"DOCK006"));
    }
}