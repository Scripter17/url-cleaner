//! [`SpecialNotFilePath`].

use crate::prelude::*;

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
        let mut acc1 = S::mask8s::splat(simd, false);
        let mut acc2 = S::mask8s::splat(simd, false);

        let mut i = 0;
        let mut r = value.len() / S::u8s::LEN + 1;

        while r != 0 {
            let chunk = S::u8s::from_slice(simd, unsafe {value.get_unchecked(i .. i + S::u8s::LEN)});

            acc1 |= chunk.simd_eq(0b00100010); // b'"'
            acc1 |= chunk.simd_eq(0b01100000); // b'`'
            acc1 |= chunk.simd_eq(0b01111011); // b'{'
            acc2 |= chunk.simd_eq(0b00101110); // b'.'
            acc2 |= chunk.simd_eq(0b00100101); // b'%'

            acc1 |= chunk.simd_lt(b'!');
            acc1 |= (chunk | 2).simd_gt(b'~');

            acc1 |= (chunk | 2).simd_eq(0b00111110); // b'<' and b'>'
            acc1 |= (chunk | 2).simd_eq(0b01011110); // b'\' and b'^'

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

        return true;
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::any::TypeId::of::<S>() == std::any::TypeId::of::<fearless_simd::Avx2>() && 16 <= value.len() {
        return simd_is_freshly_split_special_not_file_path_literal(unsafe {fearless_simd::Sse4_2::assume_supported()}, value);
    }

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
