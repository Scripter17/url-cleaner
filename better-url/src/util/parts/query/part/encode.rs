//! Encoding.

use crate::prelude::*;

/// [`QUERY_PART`] without space, allowing a cleaner "check each byte" loop.
const THING: PercentEncodeSet = QUERY_PART.remove(b' ');

/// [`application/x-www-form-urlencoded`](https://url.spec.whatwg.org/#application/x-www-form-urlencoded) encoding.
#[inline]
pub fn encode_query_part<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    encode_query_part_bytes(cow_str_to_bytes(value))
}

/// [`application/x-www-form-urlencoded`](https://url.spec.whatwg.org/#application/x-www-form-urlencoded) encoding.
pub fn encode_query_part_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    let (a, value) = percent_encode_bytes(value, &THING);
    let (b, value) = space_to_plus(value);

    (a || b, value)
}

/// Replace spaces with `+`.
pub fn space_to_plus<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    // TODO: SIMD?

    let mut changed = false;

    if let Some(i) = value.memchr(b' ') {
        changed = true;

        unsafe {
            for b in value.to_mut().as_mut_vec().get_unchecked_mut(i..) {
                if *b == b' ' {
                    *b = b'+';
                }
            }
        }
    }

    (changed, value)
}
