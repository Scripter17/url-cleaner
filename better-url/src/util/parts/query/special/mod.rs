//! Special queries.

use crate::prelude::*;

mod iter;

pub use iter::*;



/// Make a [`SpecialQuery`].
pub fn make_maybe_special_query<'a>(value: Option<Cow<'a, str>>) -> (bool, Option<Cow<'a, str>>) {
    dispatch!(Level::new(), simd => simd_make_maybe_special_query(simd, value))
}

/// [`make_maybe_special_query`] with an explicit [`Simd`].
#[simd]
pub fn simd_make_maybe_special_query<'a, S: Simd>(simd: S, value: Option<Cow<'a, str>>) -> (bool, Option<Cow<'a, str>>) {
    simd_make_maybe_special_query_bytes(simd, value.map(cow_str_to_bytes))
}

/// Make a [`SpecialQuery`] from bytes.
pub fn make_maybe_special_query_bytes<'a>(value: Option<Cow<'a, [u8]>>) -> (bool, Option<Cow<'a, str>>) {
    dispatch!(Level::new(), simd => simd_make_maybe_special_query_bytes(simd, value))
}

/// [`make_maybe_special_query_bytes`] with an explicit [`Simd`].
#[simd]
pub fn simd_make_maybe_special_query_bytes<'a, S: Simd>(simd: S, value: Option<Cow<'a, [u8]>>) -> (bool, Option<Cow<'a, str>>) {
    match value {
        None => (false, None),
        Some(value) => {
            let (changed, value) = simd_make_special_query_bytes(simd, value);

            (changed, Some(value))
        }
    }
}



/// Make a [`SpecialQuery`].
pub fn make_special_query<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    dispatch!(Level::new(), simd => simd_make_special_query(simd, value))
}

/// [`make_special_query`] with an explicit [`Simd`].
#[simd]
pub fn simd_make_special_query<'a, S: Simd>(simd: S, value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    simd_make_special_query_bytes(simd, cow_str_to_bytes(value))
}

/// Make a [`SpecialQuery`].
pub fn make_special_query_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    dispatch!(Level::new(), simd => simd_make_special_query_bytes(simd, value))
}

/// [`make_special_query_bytes`] with an explicit [`Simd`].
#[simd]
pub fn simd_make_special_query_bytes<'a, S: Simd>(simd: S, value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    match simd_count_special_query_encodes(simd, &value) {
        0 => (false, unsafe {cow_bytes_to_str_unchecked(value)}),
        x => {
            let mut ret = String::with_capacity(value.len() + x * 2);

            let mut w = 0;

            unsafe {
                for &b in &*value {
                    if SPECIAL_QUERY.contains(b) {
                        *ret.as_mut_ptr().add(w    ) = b'%';
                        *ret.as_mut_ptr().add(w + 1) = NIBBLES[b as usize >> 4];
                        *ret.as_mut_ptr().add(w + 2) = NIBBLES[b as usize & 15];

                        w += 3;
                    } else {
                        *ret.as_mut_ptr().add(w) = b;

                        w += 1;
                    }
                }

                ret.as_mut_vec().set_len(w);
            }

            (true, ret.into())
        }
    }
}



/// Make a [`SpecialQuerySegment`].
#[inline]
pub fn make_special_query_segment<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    make_special_query_segment_bytes(cow_str_to_bytes(value))
}

/// Make a [`SpecialQueryName`].
#[inline]
pub fn make_special_query_name<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_special_query_name_bytes(cow_str_to_bytes(value))
}

/// Make a [`SpecialQueryValue`].
#[inline]
pub fn make_special_query_value<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_special_query_value_bytes(cow_str_to_bytes(value))
}

/// Make a [`SpecialQuerySegment`].
pub fn make_special_query_segment_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>, Option<NonZero<usize>>) {
    let (changed, value) = percent_encode_bytes(value, &SPECIAL_QUERY_SEGMENT);

    let vs = value.memchr(b'=').and_then(|x| NonZero::new(x + 1));

    (changed, value, vs)
}

/// Make a [`SpecialQueryName`].
pub fn make_special_query_name_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &SPECIAL_QUERY_NAME)
}

/// Make a [`SpecialQueryValue`].
pub fn make_special_query_value_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    percent_encode_bytes(value, &SPECIAL_QUERY_VALUE)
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



/// Count the number of bytes in `value` in [`SPECIAL_QUERY`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(count_special_query_encodes(" ".repeat(40).as_bytes()), 40);
///
/// assert_eq!(count_special_query_encodes(b"'"), 1);
/// ```
pub fn count_special_query_encodes(value: &[u8]) -> usize {
    dispatch!(Level::new(), simd => simd_count_special_query_encodes(simd, value))
}

/// [`count_special_query_encodes`] with an explicit [`Simd`].
#[simd]
pub fn simd_count_special_query_encodes<S: Simd>(simd: S, value: &[u8]) -> usize {
    let mut ret = 0;

    #[simd]
    fn helper<S: Simd>(simd: S, chunk: &[u8]) -> S::mask8s {
        let chunk = S::u8s::from_slice(simd, chunk);

        let mut acc = S::mask8s::splat(simd, false);

        acc |= chunk.simd_eq(b'\'');

        acc |= chunk.simd_lt(b'!');
        acc |= chunk.simd_gt(b'~');

        acc |= (chunk | 0b00000001).simd_eq(0b00100011); // b'"' and b'#'
        acc |= (chunk | 0b00000010).simd_eq(0b00111110); // b'<' and b'>'

        acc
    }

    if value.len() >= S::u8s::LEN {
        let mut chunks = value.chunks_exact(S::u8s::LEN);

        for chunk in &mut chunks {
            ret += helper(simd, chunk).to_bitmask().count_ones() as usize;
        }

        if !chunks.remainder().is_empty() {
            let m = (!0) << (S::u8s::LEN - chunks.remainder().len());

            ret += (helper(simd, unsafe {value.get_unchecked(value.len() - S::u8s::LEN ..)}).to_bitmask() & m).count_ones() as usize;
        }
    } else {
        for &b in value {
            if SPECIAL_QUERY.contains(b) {
                ret += 1;
            }
        }
    }

    ret
}
