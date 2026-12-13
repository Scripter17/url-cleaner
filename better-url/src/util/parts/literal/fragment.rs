//! Fragment stuff.

use fearless_simd::{dispatch, prelude::*, Level};
use fearless_simd_macros::simd;

use crate::prelude::*;

/// If `value` is a [`MaybeFragment`] literal.
#[inline]
pub fn is_maybe_fragment_literal(value: Option<&[u8]>) -> bool {
    value.is_none_or(is_fragment_literal)
}

/// If `value` is a [`Fragment`] literal.
pub fn is_fragment_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_fragment_literal(simd, value))
}

/// [`is_fragment_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_fragment_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if value.len() < S::u8s::LEN {
        return !value.iter().any(|&b| FRAGMENT.contains(b));
    }

    let g01 = S::u8s::splat(simd, 0b01100000);
    let g02 = S::u8s::splat(simd, 0b00100010);

    let min = S::u8s::splat(simd, 0b00100001);
    let max = S::u8s::splat(simd, 0b01111110);

    let g1o = S::u8s::splat(simd, 0b00000010);
    let g11 = S::u8s::splat(simd, 0b00111110);

    let mut acc = S::mask8s::splat(simd, false);

    let mut i = 0;
    let mut r = value.len() / S::u8s::LEN + 1;

    while r != 0 {
        let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

        acc |= chunk.simd_eq(g01);
        acc |= chunk.simd_eq(g02);

        acc |= chunk.simd_lt(min);
        acc |= chunk.simd_gt(max);

        acc |= (chunk | g1o).simd_eq(g11);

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
    fn test_is_fragment_literal() {
        for b in 0..=255 {
            assert_eq!(is_fragment_literal(&[b; 256]), !FRAGMENT.contains(b), "{b} {b:08b} {:?}", b as char);
        }
    }
}
