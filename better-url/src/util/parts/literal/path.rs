//! Path stuff.

use fearless_simd::{dispatch, prelude::*, Level};
use fearless_simd_macros::simd;

use crate::prelude::*;

/// If `value` is a [`FilePath`] literal.
pub fn is_file_path_literal(value: &[u8]) -> bool {
    if matches!(value, [b'/', x, b'|'] | [b'/', x, b'|', b'/', ..] if x.is_ascii_alphabetic()) {
        return false;
    }

    is_special_not_file_path_literal(value)
}

/// If `value` is a [`SpecialNotFilePath`] literal.
pub fn is_special_not_file_path_literal(value: &[u8]) -> bool {
    if !matches!(value, &[b'/', ..]) {
        return false;
    }

    let class = value.iter().fold(0, |acc, &b| acc | SCHEME_PATH_BYTE_CLASS_DATA[b as usize]);

    if class & 3 != 0 {
        return false;
    }

    if class & 4 != 0 {
        for segment in SplitSlashesBytes(Some(value)) {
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

/// If `value` is an [`OpaquePath`] literal.
pub fn is_opaque_path_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_opaque_path_literal(simd, value))
}

/// [`is_opaque_path_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_opaque_path_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if matches!(value, &[b'/', ..] | &[.., b' ']) {
        return false;
    }

    let mut chunks = value.chunks_exact(S::u8s::LEN);

    let g1s   = S::u8s::splat(simd, 0b00100000);
    let g1gt1 = S::u8s::splat(simd, 0b01011110);

    let mut acc = S::mask8s::splat(simd, false);

    for chunk in &mut chunks {
        acc |= (S::u8s::from_slice(simd, chunk) - g1s).simd_gt(g1gt1);
    }

    acc.all_false() && !chunks.remainder().iter().any(|&b| OPAQUE_PATH.contains(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_opaque_path_literal() {
        for b in 0..=255 {
            let mut x = [b; 256];

            x[255] = b' ';

            assert!(!is_opaque_path_literal(&x));

            x[255] = b'a';

            x[0] = b'/';

            assert!(!is_opaque_path_literal(&x));

            x[0] = b'a';

            assert_eq!(is_opaque_path_literal(&x), !OPAQUE_PATH.contains(b), "{b} {b:08b} {:?}", b as char);
        }
    }
}
