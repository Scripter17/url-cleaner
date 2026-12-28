//! Fragment stuff.

use crate::prelude::*;

/// If `value` is a [`MaybeFragment`] literal.
pub fn is_maybe_fragment_literal(value: Option<&[u8]>) -> bool {
    dispatch!(Level::new(), simd => simd_is_maybe_fragment_literal(simd, value))
}

/// [`is_maybe_fragment_literal`] with an explicit [`Simd`].
pub fn simd_is_maybe_fragment_literal<S: Simd>(simd: S, value: Option<&[u8]>) -> bool {
    value.is_none_or(|value| simd_is_fragment_literal(simd, value))
}

/// If `value` is a [`Fragment`] literal.
pub fn is_fragment_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_fragment_literal(simd, value))
}

/// [`is_fragment_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_fragment_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    #[simd]
    fn helper<S: Simd>(simd: S, chunk: &[u8]) -> S::mask8s {
        let chunk = S::u8s::from_slice(simd, chunk);

        let mut acc = S::mask8s::splat(simd, false);

        acc |= chunk.simd_eq(0b01100000); // b'`'
        acc |= chunk.simd_gt(0b01111110); // b'~'

        acc |= (chunk & 0b11111101).simd_lt(0b00100001); // b'"' and < b'!'
        acc |= (chunk & 0b11111101).simd_eq(0b00111100); // b'>' -> b'<'

        acc
    }

    if value.len() >= S::u8s::LEN {
        let mut acc = S::mask8s::splat(simd, false);

        let mut chunks = value.chunks_exact(S::u8s::LEN);

        for chunk in &mut chunks {
            acc |= helper(simd, chunk);
        }

        if !chunks.remainder().is_empty() {
            acc |= helper(simd, unsafe {value.get_unchecked(value.len() - S::u8s::LEN ..)});
        }

        return acc.all_false();
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::any::TypeId::of::<S>() == std::any::TypeId::of::<fearless_simd::Avx2>() && 16 <= value.len() {
        return simd_is_fragment_literal(unsafe {fearless_simd::Sse4_2::assume_supported()}, value);
    }

    !value.iter().any(|&b| FRAGMENT.contains(b))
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
