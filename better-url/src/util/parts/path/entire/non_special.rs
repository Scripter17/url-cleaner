//! [`NonSpecialPath`].

use crate::prelude::*;

/// Encode a [`NonSpecialPath`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(make_non_special_path(""            .into()), (false, ""         .into()));
///
/// assert_eq!(make_non_special_path("abc"         .into()), (true , "/abc"     .into()));
///
/// assert_eq!(make_non_special_path("/abc/."      .into()), (true , "/abc/"    .into()));
/// assert_eq!(make_non_special_path("/abc/.."     .into()), (true , "/"        .into()));
/// assert_eq!(make_non_special_path("/abc/./ghi/" .into()), (true , "/abc/ghi/".into()));
/// assert_eq!(make_non_special_path("/abc/../ghi/".into()), (true , "/ghi/"    .into()));
///
/// assert_eq!(make_non_special_path("/."          .into()), (true , "/"        .into()));
/// assert_eq!(make_non_special_path("/.."         .into()), (true , "/"        .into()));
/// assert_eq!(make_non_special_path("/./ghi/"     .into()), (true , "/ghi/"    .into()));
/// assert_eq!(make_non_special_path("/../ghi/"    .into()), (true , "/ghi/"    .into()));
///
/// assert_eq!(make_non_special_path("/c:/."       .into()), (true , "/c:/"     .into()));
/// assert_eq!(make_non_special_path("/c:/.."      .into()), (true , "/"        .into()));
/// assert_eq!(make_non_special_path("/c:/./ghi/"  .into()), (true , "/c:/ghi/" .into()));
/// assert_eq!(make_non_special_path("/c:/../ghi/" .into()), (true , "/ghi/"    .into()));
/// ```
#[inline]
pub fn make_non_special_path<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_non_special_path_bytes(cow_str_to_bytes(value))
}



/// Encode a [`NonSpecialPath`] from bytes.
pub fn make_non_special_path_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    if value.is_empty() {
        return (false, unsafe {cow_bytes_to_str_unchecked(value)});
    }

    let prepend_slash = !matches!(&*value, [b'/', ..]);
    let mut to_encode = 0;
    let mut class = 0;

    for &b in &*value {
        class |= SCHEME_PATH_BYTE_CLASS_DATA[b as usize];
    }

    if class & 1 == 1 {
        for &b in &*value {
            to_encode += SEGMENTED_PATH.contains(b) as usize;
        }
    }



    #[inline(never)]
    fn outline<'a>(value: Cow<'a, [u8]>, to_encode: usize, prepend_slash: bool) -> Cow<'a, str> {
        match to_encode {
            0 => match prepend_slash {
                true  => unsafe {cow_bytes_to_str_unchecked(value)}.with_insert_str(0, "/"),
                false => unsafe {cow_bytes_to_str_unchecked(value)},
            },
            _ => {
                let len = value.len() + to_encode * 2 + prepend_slash as usize;

                let mut ret = String::with_capacity(len);

                if prepend_slash {
                    unsafe {
                        *ret.as_mut_ptr() = b'/';
                    }
                }

                let mut w = prepend_slash as usize;

                unsafe {
                    for &b in &*value {
                        if SEGMENTED_PATH.contains(b) {
                            *ret.as_mut_ptr().add(w    ) = b'%';
                            *ret.as_mut_ptr().add(w + 1) = NIBBLES[b as usize >> 4];
                            *ret.as_mut_ptr().add(w + 2) = NIBBLES[b as usize & 15];

                            w += 3;
                        } else {
                            *ret.as_mut_ptr().add(w) = b;

                            w += 1;
                        }
                    }

                    ret.as_mut_vec().set_len(len);
                }

                ret.into()
            }
        }
    }

    let mut value = match to_encode != 0 || prepend_slash {
        false => unsafe {cow_bytes_to_str_unchecked(value)},
        true => outline(value, to_encode, prepend_slash),
    };

    let needed_resolve = class & 4 != 0 && resolve_non_special_path(&mut value);

    (prepend_slash || to_encode != 0 || needed_resolve, value)
}



/// [`resolve_non_special_path_range`] with the full range.
#[inline]
pub fn resolve_non_special_path(value: &mut Cow<'_, str>) -> bool {
    resolve_non_special_path_range(value, ..)
}

/// Resolve an encoded non-special path using only the segments in the range of bytes.
/// # Panics
/// May or may not panic if the range does not begin with a `/` and/or does not end after the end of a segment.
pub fn resolve_non_special_path_range<B: RangeBounds<usize>>(value: &mut Cow<'_, str>, range: B) -> bool {
    let mut changed = false;

    let start = match range.start_bound() {
        Bound::Unbounded    => 0,
        Bound::Included(&x) => x,
        Bound::Excluded(&x) => x + 1,
    };

    let mut after = match range.end_bound() {
        Bound::Unbounded    => value.len(),
        Bound::Included(&x) => x + 1,
        Bound::Excluded(&x) => x,
    };

    assert!(start <= after && after <= value.len());

    debug_assert!(start == value.len() || value.as_bytes()[start] == b'/');
    debug_assert!(after == value.len() || value.as_bytes()[after] == b'/');

    let mut temp = Cow::Borrowed("You shouldn't be seeing this.");

    std::mem::swap(&mut temp, value);

    let mut temp = cow_str_to_bytes(temp);

    let mut i = start;

    while i < after {
        let left = unsafe {temp.get_unchecked(..i)};
        let rest = unsafe {temp.get_unchecked(i + 1..)};

        debug_assert_eq!(temp[i], b'/');
        debug_assert!(after == temp.len() || temp[after] == b'/');

        if let Some(x) = munch_single_dot_segment(rest) {
            changed = true;

            if x.is_empty() {
                unsafe {
                    temp.truncate_unchecked(i + 1);
                }
                break;
            } else {
                let l = rest.len() + 1 - x.len();

                temp.to_mut().drain(i .. i + l);

                after -= l;
            }
        } else if let Some(x) = munch_double_dot_segment(rest) {
            changed = true;

            let j = left.memrchr(b'/').unwrap_or(0);

            if x.is_empty() {
                unsafe {
                    temp.truncate_unchecked(j + 1);
                }
                break;
            } else {
                let l = rest.len() + 1 - x.len();

                temp.to_mut().drain(j .. i + l);

                after -= i + l - j;
            }

            i = j;
        } else if let Some(j) = unsafe {temp.get_unchecked(i + 1 .. after)}.memchr(b'/') {
            i += j + 1;
        } else {
            break;
        }
    }

    let mut temp = unsafe {cow_bytes_to_str_unchecked(temp)};

    std::mem::swap(&mut temp, value);

    changed
}



/// Convert an [`OpaquePath`] into a [`NonSpecialPath`].
pub fn opaque_path_to_non_special_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    if value.is_empty() {
        return (false, value);
    }

    value = value.with_insert_str(0, "/");

    resolve_non_special_path_range(&mut value, ..);

    (true, value)
}
