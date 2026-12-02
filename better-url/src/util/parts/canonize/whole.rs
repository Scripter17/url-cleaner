//! The whole URL.

use crate::prelude::*;

/// Bytes to keep.
const KEEPS: ByteSet = ByteSet::new().add_many(b"\t\n\r").invert();

/// Canonize the input to the URL parser.
///
/// Done automatically by [`BetterUrl::new`].
#[inline]
pub fn canonize_parser_input(value: &mut Cow<'_, str>) -> bool {
    let mut changed = false;

    if matches!(value.as_bytes(), &[..=b'\x20', ..] | &[.., ..=b'\x20']) {
        #[cold]
        fn outline(value: &mut Cow<'_, str>) {
            let start = value.bytes(). position(|b| b > 0x20).unwrap_or(0);
            let after = value.bytes().rposition(|b| b > 0x20).map_or(0, |x| x + 1);

            unsafe {
                value.retain_range_unchecked(start..after);
            }
        }

        outline(value);
        changed = true;
    }

    if memchr::memchr3(b'\t', b'\r', b'\n', value.as_bytes()).is_some() {
        #[cold]
        fn outline(value: &mut Cow<'_, str>) {
            unsafe {
                value.to_mut().as_mut_vec().retain(|&b| KEEPS.contains(b));
            }
        }

        outline(value);
        changed = true;
    }

    changed
}

/// Canonize the input to the URL parser.
///
/// Done automatically by [`BetterUrl::new`].
#[inline]
pub fn canonize_parser_input_bytes(value: &mut Cow<'_, [u8]>) -> bool {
    let mut changed = false;

    if matches!(&**value, &[..=b'\x20', ..] | &[.., ..=b'\x20']) {
        #[cold]
        fn outline(value: &mut Cow<'_, [u8]>) {
            let start = value.iter(). position(|&b| b > 0x20).unwrap_or(0);
            let after = value.iter().rposition(|&b| b > 0x20).map_or(0, |x| x + 1);

            unsafe {
                value.retain_range_unchecked(start..after);
            }
        }

        outline(value);
        changed = true;
    }

    if memchr::memchr3(b'\t', b'\r', b'\n', value).is_some() {
        #[cold]
        fn outline(value: &mut Cow<'_, [u8]>) {
            value.to_mut().retain(|&b| KEEPS.contains(b));
        }

        outline(value);
        changed = true;
    }

    changed
}
