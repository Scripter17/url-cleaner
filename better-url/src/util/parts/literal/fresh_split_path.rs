//! Freshly split paths.

use fearless_simd::{dispatch, prelude::*, Level};
use fearless_simd_macros::simd;

use crate::prelude::*;

/// If `value` is a [`SpecialNotFilePath`] literal, assuming any subsequent query and/or fragment has already been split off.
pub fn is_freshly_split_special_not_file_path_literal(value: &[u8]) -> bool {
    dispatch!(Level::new(), simd => simd_is_freshly_split_special_not_file_path_literal(simd, value))
}

/// [`is_freshly_split_special_not_file_path_literal`] with an explicit [`Simd`].
#[simd]
pub fn simd_is_freshly_split_special_not_file_path_literal<S: Simd>(simd: S, value: &[u8]) -> bool {
    if !matches!(value, &[b'/', ..]) {
        return false;
    }

    if value.len() >= S::u8s::LEN {
        #[simd]
        fn outline<S: Simd>(simd: S, value: &[u8]) -> bool {
            let g01 = S::u8s::splat(simd, 0b00100010); // "
            let g02 = S::u8s::splat(simd, 0b01100000); // `
            let g03 = S::u8s::splat(simd, 0b01111011); // {

            let min = S::u8s::splat(simd, 0b00100001); // everything below !
            let max = S::u8s::splat(simd, 0b01111110); // } (via chunk | g1o) and everything above ~

            let g1o = S::u8s::splat(simd, 0b00000010); // |'s } to above max, < to >, and \ to ^
            let g11 = S::u8s::splat(simd, 0b00111110); // < and >
            let g12 = S::u8s::splat(simd, 0b01011110); // \ and ^

            let g21 = S::u8s::splat(simd, b'.');
            let g22 = S::u8s::splat(simd, b'%');

            let mut acc1 = S::mask8s::splat(simd, false);
            let mut acc2 = S::mask8s::splat(simd, false);

            let mut i = 0;
            let mut r = value.len() / S::u8s::LEN + 1;

            while r != 0 {
                let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

                acc1 |= chunk.simd_eq(g01);
                acc1 |= chunk.simd_eq(g02);
                acc1 |= chunk.simd_eq(g03);

                acc1 |= chunk.simd_lt(min);
                acc1 |= (chunk | g1o).simd_gt(max);

                acc1 |= (chunk | g1o).simd_eq(g11);
                acc1 |= (chunk | g1o).simd_eq(g12);

                acc2 |= chunk.simd_eq(g21);
                acc2 |= chunk.simd_eq(g22);

                i += S::u8s::LEN;
                r -= 1;

                if r == 1 {
                    i = value.len() - S::u8s::LEN;
                }
            }

            if !acc1.all_false() {
                return false;
            }

            if !acc2.all_false() {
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

        outline(simd, value)
    } else {
        #[inline(never)]
        fn outline(value: &[u8]) -> bool {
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

        outline(value)
    }
}
