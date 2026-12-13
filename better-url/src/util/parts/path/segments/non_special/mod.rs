//! [`NonSpecialPathSegments`].

use crate::prelude::*;

mod iter;
pub use iter::*;

/// Encode a [`NonSpecialPathSegments`].
pub fn make_non_special_path_segments<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    percent_encode(value, &SEGMENTED_PATH)
}

/// Encode a [`NonSpecialPathSegments`] from bytes.
pub fn make_non_special_path_segments_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &SEGMENTED_PATH)
}
