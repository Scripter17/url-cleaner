//! Fragment stuff.

use crate::prelude::*;



/// Make a [`MaybeFragment`].
#[inline]
pub fn make_maybe_fragment<'a>(value: Option<Cow<'a, str>>) -> (bool, Option<Cow<'a, str>>) {
    make_maybe_fragment_bytes(value.map(cow_str_to_bytes))
}

/// Make a [`MaybeFragment`] from bytes.
pub fn make_maybe_fragment_bytes<'a>(value: Option<Cow<'a, [u8]>>) -> (bool, Option<Cow<'a, str>>) {
    match value {
        None => (false, None),
        Some(value) => {
            let (changed, value) = make_fragment_bytes(value);

            (changed, Some(value))
        }
    }
}



/// Make a [`Fragment`]/[`FragmentQuery`].
#[inline]
pub fn make_fragment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_fragment_bytes(cow_str_to_bytes(value))
}

/// Make a [`FragmentQuerySegment`].
#[inline]
pub fn make_fragment_query_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    make_fragment_query_segment_bytes(cow_str_to_bytes(value))
}



/// Make a [`Fragment`]/[`FragmentQuery`] from bytes.
#[inline]
pub fn make_fragment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &FRAGMENT)
}

/// Make a [`FragmentQuerySegment`] from bytes.
pub fn make_fragment_query_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode_bytes(value, &FRAGMENT_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}



/// Turn a [`SpecialQuery`] into a [`Fragment`]/[`FragmentQuery`].
#[inline]
pub fn special_query_to_fragment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'`')
    }
}

/// Turn a [`NonSpecialQuery`] into a [`Fragment`]/[`FragmentQuery`].
#[inline]
pub fn non_special_query_to_fragment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    unsafe {
        percent_encode_one(value, b'`')
    }
}
