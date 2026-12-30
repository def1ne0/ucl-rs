use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file};
use ucl_syntax::docker::{token_span, InstrKind};
pub struct WorkdirRelative;

impl WorkdirRelative {
    const ID: &'static str = "DOCK008";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "relative WORKDIR path";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for WorkdirRelative {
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
        
        let new_diags = file.instructions_of(InstrKind::Workdir)
            .filter_map(|instr| {
                let value = instr.value()?;
                let word = value.first_word()?;
                let text = word.text().to_string();
                if text.starts_with('/') || text.starts_with('$') {
                    return None;
                }
                let span = token_span(&word);
                let abs = match text.strip_prefix("./") {
                    Some(rest) => format!("/{rest}"),
                    None => format!("/{text}"),
                };
                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    format!("relative WORKDIR `{text}`"),
                );
                d.span = Some(span);
                d.label = Some("relative path".into());
                d.help = Some(
                    "WORKDIR is resolved against the previous WORKDIR, so relative paths \
                     depend on instruction order; absolute paths are unambiguous"
                        .into(),
                );
                d.fix = Some(Fix::new(
                    "make WORKDIR absolute",
                    [Edit::replace(span, abs)].into_iter()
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
    fn dock008_relative_workdir() {
        assert!(ids("WORKDIR app\n").contains(&"DOCK008"));
        assert!(!ids("WORKDIR /app\n").contains(&"DOCK008"));
        assert!(!ids("WORKDIR ${ROOT}/app\n").contains(&"DOCK008"));
        assert_eq!(fixed("WORKDIR app\n"), "WORKDIR /app\n");
        assert_eq!(fixed("WORKDIR ./app\n"), "WORKDIR /app\n");
    }
}