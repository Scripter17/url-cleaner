//! Path stuff.

use crate::prelude::*;

mod segment;
mod segments;
mod entire;

pub use segment::*;
pub use segments::*;
pub use entire::*;

/// Strip leading `/` and `\` efficiently.
pub fn strip_leading_forward_and_back_slashes(rest: &str) -> &str {
    unsafe {
        str::from_utf8_unchecked(strip_leading_forward_and_back_slashes_bytes(rest.as_bytes()))
    }
}

/// Strip leading `/` and `\` efficiently.
pub fn strip_leading_forward_and_back_slashes_bytes(rest: &[u8]) -> &[u8] {
    unsafe {
        for i in 0..rest.len() {
            match rest.get_unchecked(i) {
                b'/' | b'\\' => {}
                _ => return rest.get_unchecked(i..),
            }
        }
    }

    unsafe {rest.get_unchecked(rest.len()..)}
}

/// Join a [`crate::prelude::FilePath`] with an absolute path.
pub(crate) fn file_path_join_abs<'a>(old: &str, join: &'a str) -> Cow<'a, str> {
    unsafe {cow_bytes_to_str_unchecked(file_path_join_abs_bytes(old.as_bytes(), join.as_bytes()))}
}

/// Join a [`crate::prelude::FilePath`] with a relative path.
pub(crate) fn file_path_join_rel<'a>(old: &str, join: &'a str) -> Option<Cow<'a, str>> {
    file_path_join_rel_bytes(old.as_bytes(), join.as_bytes()).map(|x| unsafe {cow_bytes_to_str_unchecked(x)})
}

/// Join a [`crate::prelude::SpecialNotFilePath`]/[`crate::prelude::NonSpecialPath`] with a relative path.
pub(crate) fn non_file_path_join_rel<'a>(old: &str, join: &'a str) -> Option<Cow<'a, str>> {
    non_file_path_join_rel_bytes(old.as_bytes(), join.as_bytes()).map(|x| unsafe {cow_bytes_to_str_unchecked(x)})
}

/// Join a [`crate::prelude::FilePath`] with an absolute path.
pub(crate) fn file_path_join_abs_bytes<'a>(old: &[u8], join: &'a [u8]) -> Cow<'a, [u8]> {
    if matches!(join, [b'/' | b'\\', x, b':' | b'|', b'/' | b'\\', ..] | [b'/' | b'\\', x, b':' | b'|'] if x.is_ascii_alphabetic()) {
        join.into()
    } else if matches!(old, [b'/', x, b':', b'/', ..] | [b'/', x, b':'] if x.is_ascii_alphabetic()) {
        let mut ret = Vec::with_capacity(3 + join.len());

        ret.extend_from_slice(&old[..3]);

        ret.extend_from_slice(join);

        ret.into()
    } else {
        join.into()
    }
}

/// Join a [`crate::prelude::FilePath`] with a relative path.
pub(crate) fn file_path_join_rel_bytes<'a>(old: &[u8], join: &'a [u8]) -> Option<Cow<'a, [u8]>> {
    if join.is_empty() {
        None
    } else if matches!(join, [x, b':' | b'|', b'/' | b'\\', ..] | [x, b':' | b'|'] if x.is_ascii_alphabetic()) {
        Some(join.into())
    } else if matches!(old, [b'/', x, b':'] if x.is_ascii_alphabetic()) {
        let mut ret = Vec::with_capacity(old.len() + 1 + join.len());

        ret.extend_from_slice(old);

        ret.push(b'/');

        ret.extend_from_slice(join);

        Some(ret.into())
    } else if let Some(i @ 1..) = old.memrchr(b'/') {
        let mut ret = Vec::with_capacity(i + 1 + join.len());

        ret.extend_from_slice(&old[..i]);

        ret.push(b'/');

        ret.extend_from_slice(join);

        Some(ret.into())
    } else {
        Some(join.into())
    }
}

/// Join a [`crate::prelude::SpecialNotFilePath`]/[`crate::prelude::NonSpecialPath`] with a relative path.
pub(crate) fn non_file_path_join_rel_bytes<'a>(old: &[u8], join: &'a [u8]) -> Option<Cow<'a, [u8]>> {
    if join.is_empty() {
        None
    } else if let Some(i @ 1..) = old.memrchr(b'/') {
        let mut ret = Vec::with_capacity(i + 1 + join.len());

        ret.extend_from_slice(&old[..i]);

        ret.push(b'/');

        ret.extend_from_slice(join);

        Some(ret.into())
    } else {
        Some(join.into())
    }
}
