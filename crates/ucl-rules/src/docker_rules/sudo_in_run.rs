use crate::core::{Diag, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file, run_like};
use ucl_syntax::docker::{token_span};
pub struct SudoInRun;

impl SudoInRun {
    const ID: &'static str = "DOCK005";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "sudo in RUN";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for SudoInRun {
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

        let new_diags = run_like(file)
            .into_iter()
            .flat_map(|instr| {
                let Some(value) = instr.value() else { return vec![] };
                value
                    .word_tokens()
                    .filter(|w| w.text() == "sudo")
                    .map(|w| {
                        let span = token_span(&w);
                        let mut d = Diag::new(Self::ID, Self::SEVERITY, "sudo in RUN");
                        d.span = Some(span);
                        d.label = Some("sudo".into());
                        d.help = Some(
                            "containers usually already run as root; use USER / gosu / \
                             su-exec to change users instead of sudo (which may not even \
                             be installed)"
                                .into(),
                        );
                        d
                    })
                    .collect()
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;

    #[test]
    fn dock005_sudo() {
        assert!(ids("RUN sudo apt-get update\n").contains(&"DOCK005"));
        assert!(!ids("RUN apt-get update\n").contains(&"DOCK005"));

        assert!(ids("ONBUILD RUN sudo make install\n").contains(&"DOCK005"));
    }
}