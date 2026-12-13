//! [`SpecialNotFilePath`].

use crate::prelude::*;

/// Encode a [`SpecialNotFilePath`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(make_special_not_file_path(""            .into()), (true, "/"        .into()));
///
/// assert_eq!(make_special_not_file_path("abc"         .into()), (true, "/abc"     .into()));
///
/// assert_eq!(make_special_not_file_path("/abc/."      .into()), (true, "/abc/"    .into()));
/// assert_eq!(make_special_not_file_path("/abc/.."     .into()), (true, "/"        .into()));
/// assert_eq!(make_special_not_file_path("/abc/./ghi/" .into()), (true, "/abc/ghi/".into()));
/// assert_eq!(make_special_not_file_path("/abc/../ghi/".into()), (true, "/ghi/"    .into()));
///
/// assert_eq!(make_special_not_file_path("/."          .into()), (true, "/"        .into()));
/// assert_eq!(make_special_not_file_path("/.."         .into()), (true, "/"        .into()));
/// assert_eq!(make_special_not_file_path("/./ghi/"     .into()), (true, "/ghi/"    .into()));
/// assert_eq!(make_special_not_file_path("/../ghi/"    .into()), (true, "/ghi/"    .into()));
///
/// assert_eq!(make_special_not_file_path("/c:/."       .into()), (true, "/c:/"     .into()));
/// assert_eq!(make_special_not_file_path("/c:/.."      .into()), (true, "/"        .into()));
/// assert_eq!(make_special_not_file_path("/c:/./ghi/"  .into()), (true, "/c:/ghi/" .into()));
/// assert_eq!(make_special_not_file_path("/c:/../ghi/" .into()), (true, "/ghi/"    .into()));
/// ```
#[inline]
pub fn make_special_not_file_path<'a>(value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    make_special_not_file_path_bytes(cow_str_to_bytes(value))
}

/// Encode a [`SpecialNotFilePath`] from bytes.
pub fn make_special_not_file_path_bytes<'a>(value: Cow<'a, [u8]>) -> (bool, Cow<'a, str>) {
    if value.is_empty() {
        return (true, "/".into());
    }

    let mut changed = !matches!(&*value, [b'/' | b'\\', ..]);
    let mut class = 0;

    for &b in &*value {
        class |= SCHEME_PATH_BYTE_CLASS_DATA[b as usize];
    }

    #[inline(never)]
    fn outline<'a>(value: Cow<'a, [u8]>, class: u8, prepend_slash: bool) -> Cow<'a, str> {
        let mut to_encode = 0;

        if class & 1 == 1 {
            for &b in &*value {
                to_encode += SEGMENTED_PATH.contains(b) as usize;
            }
        }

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

    let mut value = match class & 1 == 1 || changed {
        false => unsafe {cow_bytes_to_str_unchecked(value)},
        true  => outline(value, class, changed),
    };

    changed |= class & 2 != 0 && forward_slashes              (&mut value);
    changed |= class & 4 != 0 && resolve_special_not_file_path(&mut value);

    (changed, value)
}



/// Convert a [`NonSpecialPath`] into a [`SpecialNotFilePath`].
/// # Examples
/// ```
/// use better_url::util::*;
///
/// assert_eq!(non_special_path_to_special_not_file_path("/abc/def"     .into()), (false, "/abc/def".into()));
/// assert_eq!(non_special_path_to_special_not_file_path("/abc\\def"    .into()), (true , "/abc/def".into()));
/// assert_eq!(non_special_path_to_special_not_file_path("/abc\\.\\def" .into()), (true , "/abc/def".into()));
/// assert_eq!(non_special_path_to_special_not_file_path("/abc\\..\\def".into()), (true , "/def"    .into()));
/// assert_eq!(non_special_path_to_special_not_file_path("/c:\\..\\def" .into()), (true , "/def"    .into()));
/// ```
pub fn non_special_path_to_special_not_file_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    if forward_slashes(&mut value) {
        resolve_special_not_file_path(&mut value);
        (true, value)
    } else {
        (false, value)
    }
}



/// [`resolve_non_special_path_range`] with the full range.
#[inline]
pub fn resolve_special_not_file_path(value: &mut Cow<'_, str>) -> bool {
    resolve_special_not_file_path_range(value, ..)
}

/// Resolve an encoded special not file path using only the segments in the range of bytes.
/// # Panics
/// May or may not panic if the range does not begin with a `/` and/or does not end after the end of a segment.
#[inline]
pub fn resolve_special_not_file_path_range<B: RangeBounds<usize>>(value: &mut Cow<'_, str>, range: B) -> bool {
    resolve_non_special_path_range(value, range)
}



/// Convert an [`OpaquePath`] into a [`SpecialNotFilePath`].
pub fn opaque_path_to_special_not_file_path<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    value = value.with_insert_str(0, "/");

    forward_slashes(&mut value);

    resolve_special_not_file_path(&mut value);

    (true, value)
}
