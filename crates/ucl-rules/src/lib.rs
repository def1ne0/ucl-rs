mod core;
mod rule;
pub mod env_rules;
mod util;
mod linting;
mod fix;

pub use core::{Lang, Diag, Severity, select_rules, count_by_severity};
pub use rule::{Rule};
pub use linting::{lint_source};
pub use fix::{FixStats, apply_fixes};