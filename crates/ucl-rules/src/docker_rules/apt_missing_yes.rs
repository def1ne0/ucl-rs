use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file, run_like};
use ucl_syntax::docker::{
    token_span,
};
pub struct AptMissingYes;

impl AptMissingYes {
    const ID: &'static str = "DOCK003";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "apt-get install without -y/--yes";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for AptMissingYes {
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

        const YES_FLAGS: &[&str] =
            &["-y", "--yes", "-yq", "-qy", "-qqy", "-yqq", "--assume-yes"];
        
        let new_diags = run_like(file)
            .into_iter()
            .filter_map(|instr| {
                let value = instr.value()?;
                let words = value.word_tokens().collect::<Vec<_>>();
                let apt_idx = words.iter().position(|w| w.text() == "apt-get")?;
                let install_idx = (apt_idx + 1..words.len())
                    .find(|&i| words[i].text() == "install")?;
                if words.iter().any(|w| YES_FLAGS.contains(&w.text())) {
                    return None;
                }
                let install = &words[install_idx];
                let span = token_span(install);
                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    "apt-get install without -y/--yes",
                );
                d.span = Some(span);
                d.label = Some("interactive prompt breaks the build".into());
                d.help = Some(
                    "in non-interactive builds apt-get waits for confirmation and fails; \
                     pass `-y` (or `--yes`)"
                        .into(),
                );
                if !value.is_exec_form() {
                    d.fix = Some(Fix::new(
                        "insert -y after install",
                        [Edit::insert(span.1, " -y")].into_iter(),
                    ));
                }
                Some(d)
            });
        
        diags.extend(new_diags);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::docker::*;

    #[test]
    fn dock003_apt_yes() {
        assert!(ids("RUN apt-get install curl\n").contains(&"DOCK003"));
        assert!(!ids("RUN apt-get install -y curl\n").contains(&"DOCK003"));
        assert!(!ids("RUN apt-get install --yes curl\n").contains(&"DOCK003"));
        assert_eq!(
            fixed("RUN apt-get install curl\n"),
            "RUN apt-get install -y curl\n"
        );
        assert!(ids("RUN apt-get update \\\n && apt-get install curl\n").contains(&"DOCK003"));
    }
}