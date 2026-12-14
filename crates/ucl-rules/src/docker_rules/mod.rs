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

pub mod apt_missing_yes;
pub mod file;
pub mod unpinned_base_image;
pub mod add_insted_of_copy;
pub mod apt_update_no_clean;
pub mod sudo_in_run;
pub mod missing_user;
pub mod maintainer_deprecated;
pub mod workdir_relative;
pub mod missing_healthcheck;
pub mod secret_in_env_arg;


