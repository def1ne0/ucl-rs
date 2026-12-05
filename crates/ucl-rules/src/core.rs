use ucl_syntax::{ParseError};

pub enum Lang {
    Env,
    Docker,
}

pub enum Severity {
    Error,
    Warning,
    Advice,
}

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

#[cfg(test)]
pub(crate) mod tests {
    use crate::core::{Diag, Lang};
    use crate::env_rules::all_rules;
    use crate::fix::apply_fixes;
    use crate::linting::lint_source;

    pub fn env_diags(src: &str) -> Vec<Diag> {
        lint_source(Lang::Env, src, &all_rules())
    }

    pub fn ids(src: &str) -> Vec<&'static str> {
        env_diags(src).iter().map(|d| d.rule).collect()
    }

    pub fn fixed(src: &str) -> String {
        apply_fixes(src, &env_diags(src)).0
    }

    fn first_span(src: &str, rule: &str) -> (usize, usize) {
        env_diags(src)
            .into_iter()
            .find(|d| d.rule == rule)
            .and_then(|d| d.span)
            .unwrap_or_else(|| panic!("rule {rule} did not fire"))
    }
}