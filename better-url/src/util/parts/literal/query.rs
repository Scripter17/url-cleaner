//! Query stuff.

use fearless_simd::{dispatch, prelude::*, Level};
use fearless_simd_macros::simd;

use crate::prelude::*;

/// If `value` is a [`MaybeSpecialQuery`] literal.
#[inline]
pub fn is_maybe_special_query_literal(value: Option<&[u8]>) -> bool {
    value.is_none_or(is_special_query_literal)
}

/// If `value` is a [`MaybeNonSpecialQuery`] literal.
#[inline]
pub fn is_maybe_non_special_query_literal(value: Option<&[u8]>) -> bool {
    value.is_none_or(is_non_special_query_literal)
}



/// If `value` is a [`SpecialQuery`] literal.
pub fn is_special_query_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_special_query_literal(simd, value))
}

/// If `value` is a [`NonSpecialQuery`] literal.
pub fn is_non_special_query_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_non_special_query_literal(simd, value))
}



/// [`is_special_query_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_special_query_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if value.len() < S::u8s::LEN {
        return !value.iter().any(|&b| SPECIAL_QUERY.contains(b));
    }

    let g01 = S::u8s::splat(simd, 0b00100111);
    let min = S::u8s::splat(simd, 0b00100001);
    let max = S::u8s::splat(simd, 0b01111110);

    let g1o = S::u8s::splat(simd, 0b00000001);
    let g11 = S::u8s::splat(simd, 0b00100011);

    let g2o = S::u8s::splat(simd, 0b00000010);
    let g21 = S::u8s::splat(simd, 0b00111110);

    let mut acc = S::mask8s::splat(simd, false);

    let mut i = 0;
    let mut r = value.len() / S::u8s::LEN + 1;

    while r != 0 {
        let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

        acc |= chunk.simd_eq(g01);

        acc |= chunk.simd_lt(min);
        acc |= chunk.simd_gt(max);

        acc |= (chunk | g1o).simd_eq(g11);
        acc |= (chunk | g2o).simd_eq(g21);

        i += S::u8s::LEN;
        r -= 1;

        if r == 1 {
            i = value.len() - S::u8s::LEN;
        }
    }

    acc.all_false()
}

/// [`is_non_special_query_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_non_special_query_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if value.len() < S::u8s::LEN {
        return !value.iter().any(|&b| NON_SPECIAL_QUERY.contains(b));
    }

    let min = S::u8s::splat(simd, 0b00100001);
    let max = S::u8s::splat(simd, 0b01111110);

    let g1o = S::u8s::splat(simd, 0b00000001);
    let g11 = S::u8s::splat(simd, 0b00100011);

    let g2o = S::u8s::splat(simd, 0b00000010);
    let g21 = S::u8s::splat(simd, 0b00111110);

    let mut acc = S::mask8s::splat(simd, false);

    let mut i = 0;
    let mut r = value.len() / S::u8s::LEN + 1;

    while r != 0 {
        let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

        acc |= chunk.simd_lt(min);
        acc |= chunk.simd_gt(max);

        acc |= (chunk | g1o).simd_eq(g11);
        acc |= (chunk | g2o).simd_eq(g21);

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
    fn test_is_special_query_literal() {
        for b in 0..=255 {
            assert_eq!(is_special_query_literal(&[b; 256]), !SPECIAL_QUERY.contains(b), "{b} {b:08b} {:?}", b as char);
        }
    }

    #[test]
    fn test_is_non_special_query_literal() {
        for b in 0..=255 {
            assert_eq!(is_non_special_query_literal(&[b; 256]), !NON_SPECIAL_QUERY.contains(b), "{b} {b:08b} {:?}", b as char);
        }
    }
}
