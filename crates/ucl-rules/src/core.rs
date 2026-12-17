use ucl_syntax::{ParseError};
use crate::docker_rules::add_insted_of_copy::AddInsteadOfCopy;
use crate::docker_rules::apt_missing_yes::AptMissingYes;
use crate::docker_rules::apt_update_no_clean::AptUpdateNoClean;
use crate::docker_rules::maintainer_deprecated::MaintainerDeprecated;
use crate::docker_rules::missing_healthcheck::MissingHealthcheck;
use crate::docker_rules::missing_user::MissingUser;
use crate::docker_rules::secret_in_env_arg::SecretInEnvArg;
use crate::docker_rules::sudo_in_run::SudoInRun;
use crate::docker_rules::unpinned_base_image::UnpinnedBaseImage;
use crate::docker_rules::workdir_relative::WorkdirRelative;

use crate::env_rules::crlf_line_endings::CrlfLineEndings;
use crate::env_rules::dollar_interpolation::DollarInterpolation;
use crate::env_rules::duplicate_key::DuplicateKey;
use crate::env_rules::inline_comment_in_value::InlineCommentInValue;
use crate::env_rules::key_naming::KeyNaming;
use crate::env_rules::quote_mismatch::QuoteMismatch;
use crate::env_rules::secret_value::SecretValue;
use crate::env_rules::spaces_around_equals::SpacesAroundEquals;
use crate::env_rules::trailing_whitespace::TrailingWhitespace;
use crate::env_rules::unquoted_space::UnquotedSpace;
use crate::rule::{AnyRule, DockerRule, EnvRule, Rule};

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

pub const fn env_rules() -> &'static [EnvRule] {
    &[
        EnvRule::SecretValue(SecretValue),
        EnvRule::DuplicateKey(DuplicateKey),
        EnvRule::SpacesAroundEquals(SpacesAroundEquals),
        EnvRule::InlineCommentInValue(InlineCommentInValue),
        EnvRule::KeyNaming(KeyNaming),
        EnvRule::QuoteMismatch(QuoteMismatch),
        EnvRule::CrlfLineEndings(CrlfLineEndings),
        EnvRule::UnquotedSpace(UnquotedSpace),
        EnvRule::TrailingWhitespace(TrailingWhitespace),
        EnvRule::DollarInterpolation(DollarInterpolation),
    ]
}

pub const fn all_rules() -> &'static [AnyRule] {
    &[
        // EnvRules
        AnyRule::Env(EnvRule::SecretValue(SecretValue)),
        AnyRule::Env(EnvRule::DuplicateKey(DuplicateKey)),
        AnyRule::Env(EnvRule::SpacesAroundEquals(SpacesAroundEquals)),
        AnyRule::Env(EnvRule::InlineCommentInValue(InlineCommentInValue)),
        AnyRule::Env(EnvRule::KeyNaming(KeyNaming)),
        AnyRule::Env(EnvRule::QuoteMismatch(QuoteMismatch)),
        AnyRule::Env(EnvRule::CrlfLineEndings(CrlfLineEndings)),
        AnyRule::Env(EnvRule::UnquotedSpace(UnquotedSpace)),
        AnyRule::Env(EnvRule::TrailingWhitespace(TrailingWhitespace)),
        AnyRule::Env(EnvRule::DollarInterpolation(DollarInterpolation)),
        
        // DockerRules
        AnyRule::Docker(DockerRule::UnpinnedBaseImage(UnpinnedBaseImage)),
        AnyRule::Docker(DockerRule::AddInsteadOfCopy(AddInsteadOfCopy)),
        AnyRule::Docker(DockerRule::AptMissingYes(AptMissingYes)),
        AnyRule::Docker(DockerRule::AptUpdateNoClean(AptUpdateNoClean)),
        AnyRule::Docker(DockerRule::SudoInRun(SudoInRun)),
        AnyRule::Docker(DockerRule::MissingUser(MissingUser)),
        AnyRule::Docker(DockerRule::MaintainerDeprecated(MaintainerDeprecated)),
        AnyRule::Docker(DockerRule::WorkdirRelative(WorkdirRelative)),
        AnyRule::Docker(DockerRule::MissingHealthcheck(MissingHealthcheck)),
        AnyRule::Docker(DockerRule::SecretInEnvArg(SecretInEnvArg)),
    ]
}

pub fn select_rules<'a>(only: Option<&[String]>, skip: &[String]) -> Result<Vec<&'a AnyRule>, String> {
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
        use crate::core::{all_rules, Diag, Lang};
        use crate::fix::apply_fixes;
        use crate::linting::lint_source;

        pub fn diags(src: &str) -> Vec<Diag> {
            lint_source(Lang::Env, src, all_rules().into_iter())
        }

        pub fn ids(src: &str) -> Vec<&'static str> {
            diags(src).iter().map(|d| d.rule).collect()
        }

        pub fn fixed(src: &str) -> String {
            apply_fixes(src, &diags(src)).0
        }
    }
    
    pub(crate) mod docker {
        use crate::core::{all_rules, Diag, Lang};
        use crate::fix::apply_fixes;
        use crate::linting::lint_source;

        pub fn diags(src: &str) -> Vec<Diag> {
            lint_source(Lang::Docker, src, all_rules().into_iter())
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