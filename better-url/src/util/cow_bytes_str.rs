//! Conversions between [`Cow`]s of bytes and strings.

use crate::prelude::*;

/// Convert a `Cow<'_, str>` into a `Cow<'_, [u8]>`.
#[inline]
pub fn cow_str_to_bytes<'a>(value: Cow<'a, str>) -> Cow<'a, [u8]> {
    // TODO: https://github.com/rust-lang/rust/issues/162793

    unsafe {std::mem::transmute(value)}

    // match value {
    //     Cow::Owned   (x) => Cow::Owned   (x.into    ()),
    //     Cow::Borrowed(x) => Cow::Borrowed(x.as_bytes()),
    // }
}

/// Try to convert a `Cow<'_, [u8]>` into a `Cow<'_, str>`.
/// # Errors
/// If [`str::from_utf8`] returns an error, that error and the `value` are returned.
#[inline]
pub fn try_cow_bytes_to_str<'a>(value: Cow<'a, [u8]>) -> Result<Cow<'a, str>, (std::str::Utf8Error, Cow<'a, [u8]>)> {
    // TODO: Find a faster UTF-8 validator.

    match str::from_utf8(&value) {
        Ok (_) => Ok(unsafe {cow_bytes_to_str_unchecked(value)}),
        Err(e) => Err((e, value)),
    }
}

/// Convert a `Cow<'_, [u8]>` into a `Cow<'_, str>` without checking for validity.
/// # Safety
/// `value` must be valid UTF-8.
#[inline]
pub unsafe fn cow_bytes_to_str_unchecked<'a>(value: Cow<'a, [u8]>) -> Cow<'a, str> {
    // TODO: https://github.com/rust-lang/rust/issues/162793

    unsafe {std::mem::transmute(value)}

    // match value {
    //     Cow::Owned   (x) => Cow::Owned   (unsafe {String::from_utf8_unchecked(x)}),
    //     Cow::Borrowed(x) => Cow::Borrowed(unsafe {str   ::from_utf8_unchecked(x)}),
    // }
}

/// Lossily a `Cow<'a, [u8]>` into a `Cow<'a, str>`.
#[inline]
pub fn lossy_cow_bytes_to_str<'a>(value: Cow<'a, [u8]>) -> Cow<'a, str> {
    match String::from_utf8_lossy(&value) {
        Cow::Owned   (x) => Cow::Owned(x),
        Cow::Borrowed(_) => unsafe {cow_bytes_to_str_unchecked(value)},
    }
}
