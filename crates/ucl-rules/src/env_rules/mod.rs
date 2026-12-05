mod secret_value;
mod file;
mod duplicate_key;
mod spaces_around_equals;

use secret_value::{SecretValue};
use duplicate_key::{DuplicateKey};
use crate::env_rules::spaces_around_equals::SpacesAroundEquals;
use crate::rule::{Rule};

pub fn all_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(SecretValue),
        Box::new(DuplicateKey),
        Box::new(SpacesAroundEquals)
    ]
}