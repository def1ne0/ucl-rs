use rowan::ast::AstNode;
use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::rule::{LintInput, Rule};
use crate::docker_rules::file::{file, run_like};
use ucl_syntax::docker::{
    token_span,
};

pub struct AptUpdateNoClean;

impl AptUpdateNoClean {
    const ID: &'static str = "DOCK004";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "apt-get update without cleaning the list cache";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for AptUpdateNoClean {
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
            .filter_map(|instr| {
                let value = instr.value()?;
                let words = value.word_tokens().collect::<Vec<_>>();
                let update_idx = (0..words.len().saturating_sub(1))
                    .find(|&i| words[i].text() == "apt-get" && words[i + 1].text() == "update")?;
                let flat = value.flat_text();
                if flat.contains("rm -rf /var/lib/apt/lists")
                    || flat.contains("apt-get clean")
                {
                    return None;
                }
                let update = &words[update_idx + 1];
                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    "apt-get update without cleaning the package lists",
                );
                d.span = Some(token_span(update));
                d.label = Some("cached layer bloat".into());
                d.help = Some(
                    "the updated package lists stay in the layer and bloat the image; add \
                     `&& rm -rf /var/lib/apt/lists/*` in the same RUN"
                        .into(),
                );
                if !value.is_exec_form() {
                    let r = value.syntax().text_range();
                    let end = usize::from(r.end());
                    d.fix = Some(Fix::new(
                        "append list cleanup",
                        [Edit::insert(end, " && rm -rf /var/lib/apt/lists/*")].into_iter(),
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
    use crate::fix::apply_fixes;

    #[test]
    fn dock004_apt_update_clean() {
        assert!(ids("RUN apt-get update\n").contains(&"DOCK004"));
        assert!(!ids("RUN apt-get update \\\n && rm -rf /var/lib/apt/lists/*\n").contains(&"DOCK004"));
        assert!(!ids("RUN apt-get update && apt-get clean\n").contains(&"DOCK004"));
        let (out, stats) = apply_fixes("RUN apt-get update\n", &diags("RUN apt-get update\n"));
        assert_eq!(out, "RUN apt-get update && rm -rf /var/lib/apt/lists/*\n");
        assert_eq!(stats.fixes_applied, 1);
    }
}