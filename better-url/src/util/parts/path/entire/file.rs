//! [`FilePath`].

use crate::prelude::*;

/// Encode a [`FilePath`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(make_file_path(""            .into()), (true, "/"        .into()));
///
/// assert_eq!(make_file_path("abc"         .into()), (true, "/abc"     .into()));
///
/// assert_eq!(make_file_path("/abc/."      .into()), (true, "/abc/"    .into()));
/// assert_eq!(make_file_path("/abc/.."     .into()), (true, "/"        .into()));
/// assert_eq!(make_file_path("/abc/./ghi/" .into()), (true, "/abc/ghi/".into()));
/// assert_eq!(make_file_path("/abc/../ghi/".into()), (true, "/ghi/"    .into()));
///
/// assert_eq!(make_file_path("/c:/."       .into()), (true, "/c:/"     .into()));
/// assert_eq!(make_file_path("/c:/.."      .into()), (true, "/c:/"     .into()));
/// assert_eq!(make_file_path("/c:/./ghi/"  .into()), (true, "/c:/ghi/" .into()));
/// assert_eq!(make_file_path("/c:/../ghi/" .into()), (true, "/c:/ghi/" .into()));
///
/// assert_eq!(make_file_path("/c|/."       .into()), (true, "/c:/"     .into()));
/// assert_eq!(make_file_path("/c|/.."      .into()), (true, "/c:/"     .into()));
/// assert_eq!(make_file_path("/c|/./ghi/"  .into()), (true, "/c:/ghi/" .into()));
/// assert_eq!(make_file_path("/c|/../ghi/" .into()), (true, "/c:/ghi/" .into()));
/// ```
#[inline]
pub fn make_file_path<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_file_path_bytes(cow_str_to_bytes(value))
}



/// Encode a [`FilePath`] from bytes.
pub fn make_file_path_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    if value.is_empty() {
        return (true, "/".into());
    }

    let prepend_slash = !matches!(&*value, [b'/' | b'\\', ..]);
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

    let forwarded_slashes = class &  2 != 0 && forward_slashes  (&mut value);
    let needed_resolve    = class & 12 != 0 && resolve_file_path(&mut value);

    (prepend_slash || to_encode != 0 || forwarded_slashes || needed_resolve, value)
}



/// [`resolve_non_special_path_range`] with the full range.
#[inline]
pub fn resolve_file_path(value: &mut Cow<'_, str>) -> bool {
    resolve_file_path_range(value, ..)
}

/// Resolve an encoded file path using only the segments in the range of bytes.
/// # Panics
/// May or may not panic if the range does not begin with a `/` and/or does not end after the end of a segment.
pub fn resolve_file_path_range<B: RangeBounds<usize>>(value: &mut Cow<'_, str>, range: B) -> bool {
    let mut temp = Cow::Borrowed("You shouldn't be seeing this.");

    std::mem::swap(&mut temp, value);

    let mut temp = cow_str_to_bytes(temp);
    
    let mut changed = false;

    let start = match range.start_bound() {
        Bound::Unbounded    => 0,
        Bound::Included(&x) => x,
        Bound::Excluded(&x) => x + 1,
    };

    let mut after = match range.end_bound() {
        Bound::Unbounded    => temp.len(),
        Bound::Included(&x) => x + 1,
        Bound::Excluded(&x) => x,
    };

    assert!(start <= after && after <= temp.len());

    debug_assert!(start == temp.len() || temp[start] == b'/');
    debug_assert!(after == temp.len() || temp[after] == b'/');

    let mut i = start;

    if i == 0 && matches!(&*temp, [b'/', x, b'|'] | [b'/', x, b'|', b'/', ..] if x.is_ascii_alphabetic()) {
        temp.to_mut()[2] = b':';
        changed = true;
    }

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

            let j = match left {
                [b'/', b'a'..=b'z' | b'A'..=b'Z', b':'] => i,
                _                                       => left.memrchr(b'/').unwrap_or(0),
            };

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



/// Convert a [`SpecialNotFilePath`] into a [`FilePath`].
pub fn special_not_file_path_to_file_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    match value.as_bytes() {
        [b'/', x, b'|'] | [b'/', x, b'|', b'/', ..] if x.is_ascii_alphabetic() => {
            unsafe {
                *value.to_mut().as_mut_vec().get_unchecked_mut(2) = b':';
            }
            (true, value)
        },
        _ => (false, value)
    }
}

/// Convert a [`NonSpecialPath`] into a [`FilePath`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(non_special_path_to_file_path("/abc/def"     .into()), (false, "/abc/def".into()));
/// assert_eq!(non_special_path_to_file_path("/abc\\def"    .into()), (true , "/abc/def".into()));
/// assert_eq!(non_special_path_to_file_path("/abc\\.\\def" .into()), (true , "/abc/def".into()));
/// assert_eq!(non_special_path_to_file_path("/abc\\..\\def".into()), (true , "/def"    .into()));
/// assert_eq!(non_special_path_to_file_path("/c:\\..\\def" .into()), (true , "/c:/def" .into()));
/// ```
pub fn non_special_path_to_file_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    let had_backslashes = forward_slashes(&mut value);

    match value.as_bytes() {
        [] => (true, "/".into()),
        [b'/', x, b'|'] | [b'/', x, b'|', b'/', ..] if x.is_ascii_alphabetic() => {
            unsafe {
                *value.to_mut().as_mut_vec().get_unchecked_mut(2) = b':';
            }

            if had_backslashes {
                resolve_file_path(&mut value);
            }

            (true, value)
        },
        _ => if had_backslashes {
            resolve_file_path(&mut value);
            (true, value)
        } else {
            (false, value)
        }
    }
}

/// Convert an [`OpaquePath`] into a [`FilePath`].
pub fn opaque_path_to_file_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    value = value.with_insert_str(0, "/");

    forward_slashes(&mut value);

    resolve_file_path(&mut value);

    (true, value)
}
