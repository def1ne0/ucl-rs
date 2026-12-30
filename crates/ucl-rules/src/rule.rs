use ucl_syntax::{docker::DockerFile, env::EnvFile};
use crate::core::{Diag, Lang, Severity};

use crate::env_rules::secret_value::SecretValue;
use crate::env_rules::duplicate_key::DuplicateKey;
use crate::env_rules::spaces_around_equals::SpacesAroundEquals;
use crate::env_rules::inline_comment_in_value::InlineCommentInValue;
use crate::env_rules::key_naming::KeyNaming;
use crate::env_rules::quote_mismatch::QuoteMismatch;
use crate::env_rules::crlf_line_endings::CrlfLineEndings;
use crate::env_rules::unquoted_space::UnquotedSpace;
use crate::env_rules::trailing_whitespace::TrailingWhitespace;
use crate::env_rules::dollar_interpolation::DollarInterpolation;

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

pub enum Tree<'a> {
    Env(&'a EnvFile),
    Docker(&'a DockerFile),
}

pub struct LintInput<'a> {
    pub src: &'a str,
    pub tree: Tree<'a>,
}

#[enum_dispatch::enum_dispatch]
pub trait Rule: Send + Sync {
    fn id(&self) -> &'static str;
    fn lang(&self) -> Lang;
    fn desc(&self) -> &'static str;
    fn severity(&self) -> Severity;
    fn check(&self, input: &LintInput, diags: &mut impl Extend<Diag>);
}

#[enum_dispatch::enum_dispatch(Rule)]
pub enum EnvRule {
    SecretValue(SecretValue),
    DuplicateKey(DuplicateKey),
    SpacesAroundEquals(SpacesAroundEquals),
    InlineCommentInValue(InlineCommentInValue),
    KeyNaming(KeyNaming),
    QuoteMismatch(QuoteMismatch),
    CrlfLineEndings(CrlfLineEndings),
    UnquotedSpace(UnquotedSpace),
    TrailingWhitespace(TrailingWhitespace),
    DollarInterpolation(DollarInterpolation),
}

#[enum_dispatch::enum_dispatch(Rule)]
pub enum DockerRule {
    UnpinnedBaseImage(UnpinnedBaseImage),
    AptMissingYes(AptMissingYes),
    AddInsteadOfCopy(AddInsteadOfCopy),
    AptUpdateNoClean(AptUpdateNoClean),
    SudoInRun(SudoInRun),
    MissingUser(MissingUser),
    MaintainerDeprecated(MaintainerDeprecated),
    WorkdirRelative(WorkdirRelative),
    MissingHealthcheck(MissingHealthcheck),
    SecretInEnvArg(SecretInEnvArg),
}


#[enum_dispatch::enum_dispatch(Rule)]
pub enum AnyRule {
    Env(EnvRule),
    Docker(DockerRule),
}