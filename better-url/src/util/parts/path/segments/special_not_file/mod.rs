//! [`SpecialNotFilePathSegments`].

use crate::prelude::*;

mod iter;
pub use iter::*;

/// Encode a [`SpecialNotFilePathSegments`].
pub fn make_special_not_file_path_segments<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    let (a, mut value) = percent_encode(value, &SEGMENTED_PATH);
    let b = forward_slashes(&mut value);

    (a || b, value)
}

/// Encode a [`SpecialNotFilePathSegments`] from bytes.
pub fn make_special_not_file_path_segments_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    let (a, mut value) = percent_encode_bytes(value, &SEGMENTED_PATH);
    let b = forward_slashes(&mut value);

    (a || b, value)
}

/// Replace `\\` with `/`.
pub fn forward_slashes(value: &mut Cow<'_, str>) -> bool {
    match value.memchr(b'\\') {
        Some(i) => unsafe {
            for b in value.to_mut().as_mut_vec().get_unchecked_mut(i..) {
                if *b == b'\\' {
                    *b = b'/'
                }
            }

            true
        },
        None => false
    }
}
