//! Non-special queries.

use crate::prelude::*;

mod iter;

pub use iter::*;



/// Make a [`NonSpecialQuery`].
#[inline]
pub fn make_maybe_non_special_query<'a>(value: Option<Cow<'a, str>>) -> (bool, Option<Cow<'a, str>>) {
    make_maybe_non_special_query_bytes(value.map(cow_str_to_bytes))
}

/// Make a [`NonSpecialQuery`] from bytes.
pub fn make_maybe_non_special_query_bytes<'a>(value: Option<Cow<'a, [u8]>>) -> (bool, Option<Cow<'a, str>>) {
    match value {
        None => (false, None),
        Some(value) => {
            let (changed, value) = make_non_special_query_bytes(value);

            (changed, Some(value))
        }
    }
}


/// Make a [`NonSpecialQuery`].
#[inline]
pub fn make_non_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    percent_encode(value, &NON_SPECIAL_QUERY)
}

/// Make a [`NonSpecialQuerySegment`].
pub fn make_non_special_query_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode(value, &NON_SPECIAL_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}



/// Make a [`NonSpecialQuery`].
#[inline]
pub fn make_non_special_query_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &NON_SPECIAL_QUERY)
}

/// Make a [`NonSpecialQuerySegment`].
pub fn make_non_special_query_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode_bytes(value, &NON_SPECIAL_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}



/// Turn a [`Fragment`]/[`FragmentQuery`] into a [`NonSpecialQuery`].
#[inline]
pub fn fragment_to_non_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'#')
    }
}
