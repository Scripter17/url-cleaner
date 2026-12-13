//! General utility functions.

mod cow_bytes_str;
mod split;
mod parts;
mod percent;
mod byte_set;
mod normalizer;
mod normalization_checker;
mod memchr;
mod url_string;
mod macros;
mod ext_traits;

pub use cow_bytes_str::*;
pub use split::*;
pub use parts::*;
pub use percent::*;
pub use byte_set::*;
pub use normalizer::*;
pub use normalization_checker::*;
pub use memchr::*;
pub use url_string::*;

pub(crate) use macros::*;
pub(crate) use ext_traits::*;

use std::borrow::Cow;

/// Call `f` with the `cold` attribute.
#[cold]
pub(crate) fn make_cold<F: FnOnce() -> T, T>(f: F) -> T {
    f()
}

/// Strip leading `/` and `\` efficiently.
pub fn strip_leading_forward_and_back_slashes(rest: &str) -> &str {
    unsafe {
        for i in 0..rest.len() {
            match rest.as_bytes().get_unchecked(i) {
                b'/' | b'\\' => {}
                _ => return rest.get_unchecked(i..),
            }
        }
    }

    ""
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

    b""
}

/// Join a [`crate::prelude::FilePath`] with an absolute path.
pub(crate) fn file_path_join_abs<'a>(old: &str, join: &'a str) -> Cow<'a, str> {
    match join.as_bytes() {
        [b'/', b'a'..=b'z' | b'A'..=b'Z', b':' | b'|', b'/', ..] | [b'/', b'a'..=b'z' | b'A'..=b'Z', b':' | b'|'] => join.into(),
        _ => match old.as_bytes() {
            [b'/', b'a'..=b'z' | b'A'..=b'Z', b':', b'/', ..] | [b'/', b'a'..=b'z' | b'A'..=b'Z', b':'] => format!("{}{join}", &old[..3]).into(),
            _ => join.into()
        }
    }
}

/// Join a [`crate::prelude::FilePath`] with a relative path.
pub(crate) fn file_path_join_rel<'a>(old: &str, join: &'a str) -> Option<Cow<'a, str>> {
    match join.as_bytes() {
        [] => None,
        [b'a'..=b'z' | b'A'..=b'Z', b':' | b'|', b'/' | b'\\', ..] | [b'a'..=b'z' | b'A'..=b'Z', b':' | b'|'] => Some(join.into()),
        _ => {
            let (x, _) = old.rsplit_once('/').unwrap_or_default();
            Some(format!("{x}/{join}").into())
        }
    }
}

/// Join a [`crate::prelude::SpecialNotFilePath`]/[`crate::prelude::NonSpecialPath`] with a relative path.
pub(crate) fn non_file_path_join_rel<'a>(old: &str, join: &'a str) -> Option<Cow<'a, str>> {
    if join.is_empty() {
        None
    } else {
        let (x, _) = old.rsplit_once('/').unwrap_or_default();
        Some(format!("{x}/{join}").into())
    }
}
