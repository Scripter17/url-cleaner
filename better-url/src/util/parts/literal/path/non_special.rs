//! [`NonSpecialPath`].

use crate::prelude::*;

/// If `value` is a [`NonSpecialPath`] literal.
pub fn is_non_special_path_literal(value: &[u8]) -> bool {
    let class = value.iter().fold(0, |acc, &b| acc | SCHEME_PATH_BYTE_CLASS_DATA[b as usize]);

    if class & 1 != 0 {
        return false;
    }

    if class & 4 != 0 {
        for segment in value.split(|&b| b == b'/' || b == b'\\') {
            if let Some(x) = munch_single_dot(segment) {
                if x.is_empty() {
                    return false;
                }

                if let Some(b"") = munch_single_dot(x) {
                    return false;
                }
            }
        }
    }

    true
}
