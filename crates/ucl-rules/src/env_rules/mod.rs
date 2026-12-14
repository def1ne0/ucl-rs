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

pub mod secret_value;
pub mod file;
pub mod duplicate_key;
pub mod spaces_around_equals;
pub mod inline_comment_in_value;
pub mod key_naming;
pub mod quote_mismatch;
pub mod crlf_line_endings;
pub mod unquoted_space;
pub mod trailing_whitespace;
pub mod dollar_interpolation;
