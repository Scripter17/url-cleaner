//! Fragment queries.

use crate::prelude::*;

mod iter;

pub use iter::*;



/// Make a [`FragmentQuerySegment`].
#[inline]
pub fn make_fragment_query_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    make_fragment_query_segment_bytes(cow_str_to_bytes(value))
}

/// Make a [`FragmentQueryName`].
#[inline]
pub fn make_fragment_query_name<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_fragment_query_name_bytes(cow_str_to_bytes(value))
}

/// Make a [`FragmentQueryValue`].
#[inline]
pub fn make_fragment_query_value<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_fragment_query_value_bytes(cow_str_to_bytes(value))
}

/// Make a [`FragmentQuerySegment`] from bytes.
pub fn make_fragment_query_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode_bytes(value, &FRAGMENT_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}

/// Make a [`FragmentQueryName`].
pub fn make_fragment_query_name_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &FRAGMENT_QUERY_NAME)
}

/// Make a [`FragmentQueryValue`].
pub fn make_fragment_query_value_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &FRAGMENT_QUERY_VALUE)
}
