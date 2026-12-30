use ucl_syntax::docker::{token_span, InstrKind};
use crate::core::{Diag, Edit, Fix, Lang, Severity};
use crate::docker_rules::file::{arg_words, file};
use crate::rule::{LintInput, Rule};

pub struct AddInsteadOfCopy;

impl AddInsteadOfCopy {
    const ID: &'static str = "DOCK002";
    const LANG: Lang = Lang::Docker;
    const DESC: &'static str = "use COPY instead of ADD";
    const SEVERITY: Severity = Severity::Warning;
}

impl Rule for AddInsteadOfCopy {
    fn id(&self) -> &'static str { Self::ID }
    fn lang(&self) -> Lang { Self::LANG }
    fn desc(&self) -> &'static str { Self::DESC }
    fn severity(&self) -> Severity { Self::SEVERITY }

    fn check(&self, input: &LintInput, diags: &mut impl Extend<Diag>) {
        let Some(file) = file(input) else { return; };
        
        let new_diags = file.instructions_of(InstrKind::Add)
            .filter_map(|instr| {
                let value = instr.value()?;
                let words = arg_words(&value);
                let has_url = words.iter().any(|w| {
                    w.text().starts_with("http://") || w.text().starts_with("https://")
                });
                if has_url {
                    return None; // ADD is the only way to fetch remote files at build time
                }
                let tar_like = words.iter().any(|w| {
                    let t = w.text();
                    t.ends_with(".tar") || t.ends_with(".tar.gz") || t.ends_with(".tgz")
                });

                let keyword = instr.keyword_token()?;
                let kw_span = token_span(&keyword);
                let mut d = Diag::new(
                    Self::ID,
                    Self::SEVERITY,
                    "use COPY instead of ADD for local files",
                );
                d.span = Some(kw_span);
                d.label = Some("ADD".into());
                d.help = Some(if tar_like {
                    "ADD auto-extracts tar archives; if that is intended, ignore this \
                     warning, otherwise switch to COPY"
                        .into()
                } else {
                    "ADD also fetches URLs and unpacks archives; COPY is predictable — \
                     same syntax, no magic"
                        .into()
                });
                if !tar_like {
                    d.fix = Some(Fix::new(
                        "replace ADD with COPY",
                        [Edit::replace(kw_span, "COPY")].into_iter(),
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
    fn dock002_add_vs_copy() {
        assert!(ids("ADD app.py /app/\n").contains(&"DOCK002"));
        assert_eq!(fixed("ADD app.py /app/\n"), "COPY app.py /app/\n");

        assert!(!ids("ADD https://example.com/f.tar.gz /tmp/\n").contains(&"DOCK002"));

        let d = diags("ADD archive.tar.gz /opt/\n")
            .into_iter()
            .filter(|d| d.rule == "DOCK002")
            .collect::<Vec<_>>();
        assert_eq!(d.len(), 1);
        assert!(d[0].fix.is_none());
    }
}