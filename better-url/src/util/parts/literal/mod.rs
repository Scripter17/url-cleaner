//! Functions that check if inputs are literals of certain types.

use crate::prelude::*;

mod simple_pqf;
mod fresh_split_path;
mod path;
mod query;
mod fragment;

pub use simple_pqf::*;
pub use fresh_split_path::*;
pub use path::*;
pub use query::*;
pub use fragment::*;

/// If `value` is [`None`] or a [`Userinfo`] literal.
pub fn is_maybe_userinfo_literal(value: Option<&[u8]>) -> bool {
    value.is_none_or(is_userinfo_literal)
}

/// If `value` is a [`Userinfo`] literal.
pub fn is_userinfo_literal(value: &[u8]) -> bool {
    if matches!(value, &[] | &[.., b':']) {
        return false;
    }

    let mut found_colon = false;

    for &b in value {
        match b {
            b':' if !found_colon => found_colon = true,
            b => if USERINFO.contains(b) {return false}
        }
    }

    true
}
