//! [`SpecialNotFilePathSegment`].

use crate::prelude::*;

/// Encode a [`SpecialNotFilePathSegment`].
pub fn make_special_not_file_path_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    percent_encode(value, &PATH_SEGMENT)
}

/// Encode a [`SpecialNotFilePathSegment`] from bytes.
pub fn make_special_not_file_path_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &PATH_SEGMENT)
}



/// Convert a [`NonSpecialPathSegment`] into a [`SpecialNotFilePathSegment`].
pub fn non_special_path_segment_to_special_not_file_path_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'\\')
    }
}
