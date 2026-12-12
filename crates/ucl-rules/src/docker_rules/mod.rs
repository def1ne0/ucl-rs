//! | id      | rule                              | severity | auto-fix |
//! |---------|-----------------------------------|----------|----------|
//! | DOCK001 | unpinned base image (`FROM`)      | warning  | —        |
//! | DOCK002 | `ADD` instead of `COPY`           | warning  | yes*     |
//! | DOCK003 | `apt-get install` without `-y`    | warning  | yes      |
//! | DOCK004 | `apt-get update` w/o cache clean  | warning  | yes      |
//! | DOCK005 | `sudo` in `RUN`                   | warning  | —        |
//! | DOCK006 | final stage runs as root          | warning  | —        |
//! | DOCK007 | deprecated `MAINTAINER`           | advice   | yes      |
//! | DOCK008 | relative `WORKDIR`                | warning  | yes      |
//! | DOCK009 | no `HEALTHCHECK`                  | advice   | —        |
//! | DOCK010 | secrets in `ENV` / `ARG`          | error    | —        |

mod apt_missing_yes;
mod file;
mod unpinned_base_image;
mod add_insted_of_copy;
mod apt_update_no_clean;
mod sudo_in_run;
mod missing_user;
mod maintainer_deprecated;
mod workdir_relative;
mod missing_healthcheck;
mod secret_in_env_arg;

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
use crate::rule::Rule;

pub fn all_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(UnpinnedBaseImage),
        Box::new(AptMissingYes),
        Box::new(AddInsteadOfCopy),
        Box::new(AptMissingYes),
        Box::new(AptUpdateNoClean),
        Box::new(SudoInRun),
        Box::new(MissingUser),
        Box::new(MaintainerDeprecated),
        Box::new(WorkdirRelative),
        Box::new(MissingHealthcheck),
        Box::new(SecretInEnvArg),
    ]
}

