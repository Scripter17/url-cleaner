//! Special queries.

use crate::prelude::*;

mod iter;

pub use iter::*;



/// Make a [`MaybeSpecialQuery`].
#[inline]
pub fn make_maybe_special_query<'a>(value: Option<Cow<'a, str>>) -> (bool, Option<Cow<'a, str>>) {
    make_maybe_special_query_bytes(value.map(cow_str_to_bytes))
}

/// Make a [`MaybeSpecialQuery`] from bytes.
pub fn make_maybe_special_query_bytes<'a>(value: Option<Cow<'a, [u8]>>) -> (bool, Option<Cow<'a, str>>) {
    match value {
        None => (false, None),
        Some(value) => {
            let (changed, value) = make_special_query_bytes(value);

            (changed, Some(value))
        }
    }
}



/// Make a [`SpecialQuery`].
#[inline]
pub fn make_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    percent_encode(value, &SPECIAL_QUERY)
}

/// Make a [`SpecialQuerySegment`].
pub fn make_special_query_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode(value, &SPECIAL_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}



/// Make a [`SpecialQuery`].
#[inline]
pub fn make_special_query_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &SPECIAL_QUERY)
}

/// Make a [`SpecialQuerySegment`].
pub fn make_special_query_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode_bytes(value, &SPECIAL_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}



/// Turn a [`NonSpecialQuery`] into a [`SpecialQuery`].
#[inline]
pub fn non_special_query_to_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'`')
    }
}

/// Turn a [`Fragment`]/[`FragmentQuery`] into a [`SpecialQuery`].
#[inline]
pub fn fragment_to_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'#')
    }
}
