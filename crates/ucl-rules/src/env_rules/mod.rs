//! | id     | rule                     | severity | auto-fix |
//! |--------|--------------------------|----------|----------|
//! | ENV001 | plaintext secret         | error    | —        |
//! | ENV002 | duplicate key            | error    | —        |
//! | ENV003 | spaces around `=`        | advice   | yes      |
//! | ENV004 | inline comment in value  | advice   | yes      |
//! | ENV005 | key not UPPER_SNAKE_CASE | warning  | —        |
//! | ENV006 | unbalanced quotes        | warning  | —        |
//! | ENV007 | CRLF line endings        | advice   | yes      |
//! | ENV008 | unquoted value w/ space  | advice   | yes      |
//! | ENV009 | trailing whitespace      | advice   | yes      |
//! | ENV010 | `$` interpolation        | warning  | —        |

mod secret_value;
mod file;
mod duplicate_key;
mod spaces_around_equals;
mod inline_comment_in_value;
mod key_naming;
mod quote_mismatch;
mod crlf_line_endings;
mod unquoted_space;
mod trailing_whitespace;
mod dollar_interpolation;

use secret_value::{SecretValue};
use duplicate_key::{DuplicateKey};
use crate::env_rules::crlf_line_endings::CrlfLineEndings;
use crate::env_rules::dollar_interpolation::DollarInterpolation;
use crate::env_rules::inline_comment_in_value::InlineCommentInValue;
use crate::env_rules::key_naming::KeyNaming;
use crate::env_rules::quote_mismatch::QuoteMismatch;
use crate::env_rules::spaces_around_equals::SpacesAroundEquals;
use crate::env_rules::trailing_whitespace::TrailingWhitespace;
use crate::env_rules::unquoted_space::UnquotedSpace;
use crate::rule::{Rule};

pub fn all_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(SecretValue),
        Box::new(DuplicateKey),
        Box::new(SpacesAroundEquals),
        Box::new(InlineCommentInValue),
        Box::new(KeyNaming),
        Box::new(QuoteMismatch),
        Box::new(CrlfLineEndings),
        Box::new(UnquotedSpace),
        Box::new(TrailingWhitespace),
        Box::new(DollarInterpolation),
    ]
}