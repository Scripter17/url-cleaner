//! [`FilePathSegments`].

use crate::prelude::*;

mod iter;
pub use iter::*;

/// Encode a [`FilePathSegments`].
pub fn make_file_path_segments<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_special_not_file_path_segments(value)
}

/// Encode a [`FilePathSegments`] from bytes.
pub fn make_file_path_segments_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    make_special_not_file_path_segments_bytes(value)
}
