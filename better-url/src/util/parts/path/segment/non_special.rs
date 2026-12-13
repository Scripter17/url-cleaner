//! [`NonSpecialPathSegment`].

use crate::prelude::*;

/// Encode a [`NonSpecialPathSegment`].
pub fn make_non_special_path_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    percent_encode(value, &PATH_SEGMENT)
}

/// Encode a [`NonSpecialPathSegment`] from bytes.
pub fn make_non_special_path_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &PATH_SEGMENT)
}
