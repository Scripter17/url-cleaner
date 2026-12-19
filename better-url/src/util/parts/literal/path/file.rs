//! [`FilePath`].

use crate::prelude::*;

/// If `value` is a [`FilePath`] literal.
pub fn is_file_path_literal(value: &[u8]) -> bool {
    if matches!(value, [b'/', x, b'|'] | [b'/', x, b'|', b'/', ..] if x.is_ascii_alphabetic()) {
        return false;
    }

    is_special_not_file_path_literal(value)
}
