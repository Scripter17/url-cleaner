//! Simple pqf.

use fearless_simd::{dispatch, prelude::*, Level};
use fearless_simd_macros::simd;

use crate::prelude::*;

/// If `value` is a simple path, query, and fragment.
///
/// Specifically, if it starts with a `/` and contains only value that can appear in a [`SpecialNotFilePath`], [`SpecialQuery`], and [`Fragment`], *except* for `%` and `.`.
pub fn is_special_not_file_simple_pqf_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_special_not_file_simple_pqf_literal(simd, value))
}

/// [`is_special_not_file_simple_pqf_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_special_not_file_simple_pqf_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if !matches!(value, &[b'/', ..]) {
        return false;
    }

    if value.len() < S::u8s::LEN {
        return !value.iter().any(|&b| FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL.contains(b));
    }

    let g01 = S::u8s::splat(simd, 0b00100010);
    let g02 = S::u8s::splat(simd, 0b00101110);
    let g03 = S::u8s::splat(simd, 0b01100000);
    let g04 = S::u8s::splat(simd, 0b01111011);
    let g05 = S::u8s::splat(simd, 0b01111101);

    let min = S::u8s::splat(simd, 0b00100001);
    let max = S::u8s::splat(simd, 0b01111110);

    let g1o = S::u8s::splat(simd, 0b00000010);
    let g11 = S::u8s::splat(simd, 0b00100111);
    let g12 = S::u8s::splat(simd, 0b00111110);
    let g13 = S::u8s::splat(simd, 0b01011110);

    let mut acc = S::mask8s::splat(simd, false);

    let mut i = 0;
    let mut r = value.len() / S::u8s::LEN + 1;

    while r != 0 {
        let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

        acc |= chunk.simd_eq(g01);
        acc |= chunk.simd_eq(g02);
        acc |= chunk.simd_eq(g03);
        acc |= chunk.simd_eq(g04);
        acc |= chunk.simd_eq(g05);

        acc |= chunk.simd_lt(min);
        acc |= chunk.simd_gt(max);

        acc |= (chunk | g1o).simd_eq(g11);
        acc |= (chunk | g1o).simd_eq(g12);
        acc |= (chunk | g1o).simd_eq(g13);

        i += S::u8s::LEN;
        r -= 1;

        if r == 1 {
            i = value.len() - S::u8s::LEN;
        }
    }

    acc.all_false()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_special_not_file_simple_pqf_literal() {
        assert!(!is_special_not_file_simple_pqf_literal(b""));

        for b in 0..=255 {
            let mut x = [b; 256];

            x[0] = b'a';

            assert!(!is_special_not_file_simple_pqf_literal(&x));

            x[0] = b'/';

            assert_eq!(is_special_not_file_simple_pqf_literal(&x), !FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL.contains(b), "{b} {b:08b} {:?}", b as char);
        }
    }
}
