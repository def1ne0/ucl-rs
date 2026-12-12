use ucl_syntax::{ParseError};
use crate::{docker_rules, env_rules};
use crate::rule::Rule;

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub enum Lang {
    Env,
    Docker,
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Advice,
}


#[derive(Debug, Clone)]
pub struct Edit {
    pub range: (usize, usize),
    pub replace: String,
}

impl Edit {
    pub fn delete(range: (usize, usize)) -> Edit {
        Edit { range, replace: String::new() }
    }

    pub fn insert(pos: usize, text: impl Into<String>) -> Edit {
        Edit { range: (pos, pos), replace: text.into() }
    }

    pub fn replace(range: (usize, usize), text: impl Into<String>) -> Edit {
        Edit { range, replace: text.into() }
    }
}

#[derive(Debug, Clone)]
pub struct Fix {
    pub desc: String,
    pub edits: Vec<Edit>,
}

impl Fix {
    #[inline]
    pub fn new(desc: impl Into<String>, edits: impl Iterator<Item = Edit>) -> Self {
        Fix { desc: desc.into(), edits: edits.collect() }
    }
}

#[derive(Debug, Clone)]
pub struct Diag {
    pub rule: &'static str,
    pub severity: Severity,
    pub msg: String,
    pub label: Option<String>,
    pub help: Option<String>,
    pub span: Option<(usize, usize)>,
    pub fix: Option<Fix>,
}

impl Diag {
    #[inline]
    pub fn new(
        rule: &'static str,
        severity: Severity,
        msg: impl Into<String>
    ) -> Self {
        Diag { rule, severity, msg: msg.into(), label: None, help: None, span: None, fix: None }
    }

    pub fn parse_err(err: &ParseError) -> Diag {
        let mut d = Diag::new("SYNTAX", Severity::Error, err.msg.clone());
        d.span = Some(err.span);
        d
    }

    pub fn is_fixable(&self) -> bool {
        self.fix.is_some()
    }
}

pub fn all_rules() -> Vec<Box<dyn Rule>> {
    let mut rules = Vec::with_capacity(20);
    rules.extend(env_rules::all_rules());
    rules.extend(docker_rules::all_rules());
    rules
}

// TODO: make enum for errors
pub fn select_rules(only: Option<&[String]>, skip: &[String]) -> Result<Vec<Box<dyn Rule>>, String> {
    let all = all_rules();
    let known: Vec<&'static str> = all.iter().map(|r| r.id()).collect();

    let check_ids = |ids: &[String]| -> Option<String> {
        let unknown: Vec<&String> = ids
            .iter()
            .filter(|id| !known.contains(&id.as_str()))
            .collect();

        (!unknown.is_empty()).then(|| {
            format!(
                "unknown rule id(s): {}",
                unknown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
            )
        })
    };

    if let Some(err) = check_ids(skip) {
        return Err(err);
    }

    if let Some(only) = only {
        if let Some(err) = check_ids(only) {
            return Err(err);
        }
    }

    let selected = all
        .into_iter()
        .filter(|r| {
            if let Some(only) = only {
                only.iter().any(|id| id == r.id())
            } else {
                true
            }
        })
        .filter(|r| !skip.iter().any(|id| id == r.id()))
        .collect::<Vec<_>>();

    if selected.is_empty() {
        return Err("no rules selected".to_string());
    }

    Ok(selected)
}

pub fn count_by_severity(diags: &[&Diag]) -> (usize, usize, usize) {
    let e = diags.iter().filter(|d| d.severity == Severity::Error).count();
    let w = diags.iter().filter(|d| d.severity == Severity::Warning).count();
    let a = diags.iter().filter(|d| d.severity == Severity::Advice).count();

    (e, w, a)
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::fix::apply_fixes;
    
    pub(crate) mod env {
        use crate::core::{Diag, Lang};
        use crate::env_rules::all_rules;
        use crate::fix::apply_fixes;
        use crate::linting::lint_source;

        pub fn diags(src: &str) -> Vec<Diag> {
            lint_source(Lang::Env, src, &all_rules())
        }

        pub fn ids(src: &str) -> Vec<&'static str> {
            diags(src).iter().map(|d| d.rule).collect()
        }

        pub fn fixed(src: &str) -> String {
            apply_fixes(src, &diags(src)).0
        }
    }
    
    pub(crate) mod docker {
        use crate::core::{Diag, Lang};
        use crate::docker_rules::all_rules;
        use crate::fix::apply_fixes;
        use crate::linting::lint_source;

        pub fn diags(src: &str) -> Vec<Diag> {
            lint_source(Lang::Docker, src, &all_rules())
        }

        pub fn ids(src: &str) -> Vec<&'static str> {
            diags(src).iter().map(|d| d.rule).collect()
        }

        pub fn fixed(src: &str) -> String {
            apply_fixes(src, &diags(src)).0
        }
    }

    fn first_span(src: &str, rule: &str) -> (usize, usize) {
        env::diags(src)
            .into_iter()
            .find(|d| d.rule == rule)
            .and_then(|d| d.span)
            .unwrap_or_else(|| panic!("rule {rule} did not fire"))
    }

    #[test]
    fn spans_are_precise() {
        assert_eq!(first_span("FOO = bar\n", "ENV003"), (4, 5));
        assert_eq!(first_span("KEY=value # note\n", "ENV004"), (10, 16));
        assert_eq!(first_span("A=1   \n", "ENV009"), (3, 6));
    }

    #[test]
    fn mixed_rules_do_not_collide() {
        let src = "FOO = hello world   \n";
        let (out, stats) = apply_fixes(src, &env::diags(src));
        assert_eq!(out, "FOO=\"hello world\"\n");
        assert_eq!(stats.fixes_skipped, 0);
    }
}