//! [`OpaquePath`].

use crate::prelude::*;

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
