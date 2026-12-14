use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use miette::{NamedSource, Report};
use ucl_rules::{
    fix::apply_fixes,
    core::{count_by_severity, Diag, Lang, select_rules},
    linting::lint_source,
};
use crate::file_discovery::discover;
use rayon::prelude::*;
use ucl_rules::rule::AnyRule;
use crate::diagnostic_rendering::DiagView;

/// Per file lint result
pub struct FileLint {
    path: PathBuf,
    lang: Lang,
    src: String,
    diags: Vec<Diag>,
    fixed: usize,
    read_error: Option<String>,
}

pub(crate) fn redact_source(raw: &str, secrets: &[(usize, usize)]) -> Arc<str> {
    if secrets.is_empty() {
        return Arc::from(raw);
    }

    let mut bytes = raw.as_bytes().to_vec();

    for &(start, end) in secrets {
        if end <= bytes.len() && start < end {
            bytes[start..end].fill(b'*');
        }
    }

    let masked = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());

    Arc::from(masked)
}

pub fn run_lint(
    paths: &[PathBuf],
    fix: bool,
    only: Option<&[String]>,
    skip: &[String]) -> ExitCode
{
    let rules = match select_rules(only, skip) {
        Ok(rules) => rules,
        Err(err) => {
            eprintln!("ucl: {err} (see `ucl rules` for the list of ids)");
            return ExitCode::from(2);
        }
    };

    let files = match discover(paths) {
        Ok(files) => files,
        Err(errs) => {
            for e in &errs {
                eprintln!("ucl: {e}");
            }

            return ExitCode::from(2);
        }
    };

    if files.is_empty() {
        eprintln!("ucl: no `.env` or `Dockerfile` found");
        return ExitCode::SUCCESS;
    }

    let mut lints = files
        .par_iter()
        .map(|(path, lang)| lint_one(path, *lang, rules.iter().copied()))
        .collect::<Vec<_>>();

    lints.sort_by(|a, b| a.path.cmp(&b.path));

    if fix {
        lints
            .par_iter_mut()
            .for_each(|file| {
                if file.read_error.is_some() {
                    return;
                }

                let (new_src, stats) = apply_fixes(&file.src, &file.diags);

                if stats.fixes_applied > 0 {
                    match fs::write(&file.path, &new_src) {
                        Err(err) => {
                            file.read_error = Some(format!("cannot write: {err}"));
                        },
                        Ok(()) => {
                            file.fixed = stats.fixes_applied;
                            file.src = new_src;
                            file.diags = lint_source(file.lang, &file.src, rules.iter().copied());
                        }
                    }
                }
            });
    }

    for file in &lints {
        if let Some(err) = &file.read_error {
            eprintln!("ucl: {}: {err}", file.path.display());
            continue;
        }

        let secret_spans = file.diags
            .iter()
            .filter(|d| d.rule == "ENV001" || d.rule == "DOCK010")
            .filter_map(|d| d.span)
            .collect::<Vec<_>>();

        let named_source = NamedSource::new(
            file.path.display().to_string(),
            redact_source(
                &file.src,
                &secret_spans
            )
        );

        for diag in &file.diags {
            let report = Report::new(DiagView { diag: diag.clone()})
                .with_source_code(named_source.clone());
            eprintln!("{report:?}");
        }

        if file.fixed > 0 {
            eprintln!("ucl: auto-fixed {} issue(s) in {}", file.fixed, file.path.display());
        }
    }

    let diags = lints
        .iter()
        .flat_map(|f| f.diags.iter())
        .collect::<Vec<_>>();

    let read_errs = lints.iter().filter(|f| f.read_error.is_some()).count();
    let (errs, warns, advices) = count_by_severity(&diags);
    let fixable = diags.iter().filter(|d| d.is_fixable()).count();
    let fixed_total = lints.iter().map(|f| f.fixed).sum::<usize>();
    let checked = lints.len();

    if read_errs > 0 {
        return ExitCode::from(2);
    }

    if diags.is_empty() {
        if fixed_total > 0 {
            eprintln!("ucl: auto-fixed {fixed_total} issue(s); no problems remain in {checked} file(s)");
        } else {
            eprintln!("ucl: no problems found in {checked} file(s)");
        }

        return ExitCode::SUCCESS;
    }

    eprintln!(
        "ucl: found {} problem(s) in {} file(s): {} error(s), {} warning(s), {} advice",
        diags.len(),
        lints.iter().filter(|f| !f.diags.is_empty()).count(),
        errs,
        warns,
        advices,
    );

    if fixable > 0 && !fix {
        eprintln!("ucl: {fixable} of them can be fixed automatically — run with --fix");
    }

    ExitCode::from(1)
}

pub(crate) fn lint_one<'a>(path: &Path, lang: Lang, rules: impl IntoIterator<Item = &'a AnyRule>) -> FileLint {
    let mut file = FileLint {
        path: path.to_path_buf(),
        lang,
        src: String::new(),
        diags: Vec::new(),
        fixed: 0,
        read_error: None,
    };

    match fs::read_to_string(path) {
        Ok(src) => {
            file.diags = lint_source(lang, &src, rules);
            file.src = src;
        },
        Err(err) => file.read_error = Some(format!("cannot read: {err}")),
    }

    file
}

#[cfg(test)]
mod tests {
    use ucl_rules::core::{Lang, all_rules};
    use ucl_rules::linting::lint_source;

    #[test]
    fn lint_source_end_to_end() {
        let rules = all_rules();
        let diags = lint_source(Lang::Env, "A = 1\n", rules.iter());
        assert!(diags.iter().any(|d| d.rule == "ENV003"));
    }
}