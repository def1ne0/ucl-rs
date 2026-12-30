use crate::core::{Diag, Lang, Severity, Edit, Fix};
use crate::env_rules::file::file;
use crate::rule::{LintInput, Rule};

pub struct CrlfLineEndings;

impl CrlfLineEndings {
    const ID: &'static str = "ENV007";
    const LANG: Lang = Lang::Env;
    const DESC: &'static str = "CRLF line endings";
    const SEVERITY: Severity = Severity::Advice;
}

impl Rule for CrlfLineEndings {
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
        let Some(_) = file(input) else { return; };

        let positions = input.src
            .match_indices("\r\n")
            .map(|(i, _)| i)
            .collect::<Vec<_>>();

        if positions.is_empty() { return; }

        let edits = positions
            .iter()
            .map(|&i| Edit::delete((i, i + 1)))
            .collect::<Vec<_>>();

        let mut d = Diag::new(
            Self::ID,
            Self::SEVERITY,
            format!("CRLF line endings ({} lines)", positions.len()),
        );
        d.span = Some((positions[0], positions[0] + 2));
        d.label = Some("first CRLD".into());
        d.help = Some(
            "mixed line endings confuse diffs and some dotenv parsers; run with `--fix` \
             to convert the file to LF"
                .into(),
        );
        d.fix = Some(Fix::new("convert CRLF to LF", edits.into_iter()));

        
        diags.extend([d]);
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::env::{ids, fixed};

    #[test]
    fn env007_crlf() {
        assert_eq!(ids("A=1\r\nB=2\r\n"), ["ENV007"]);
        assert_eq!(fixed("A=1\r\nB=2\r\n"), "A=1\nB=2\n");
        assert!(!ids("A=1\nB=2\n").contains(&"ENV007"));
    }
}