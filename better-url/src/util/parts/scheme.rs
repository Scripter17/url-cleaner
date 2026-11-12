//! Scheme stuff.

use crate::prelude::*;

/// Make a scheme.
/// # Errors
/// If the scheme is invalid, returns the error [`InvalidScheme`].
pub fn make_scheme<'a, T: Into<Cow<'a, str>>>(value: T) -> Result<(bool, Cow<'a, str>, SchemeDetails), InvalidScheme> {
    let mut value = value.into();
    let (changed, details) = SchemeDetails::parse_input(&value)?;

    if let Some(value) = details.as_known_str() {
        return Ok((changed, value.into(), details));
    }

    if changed {
        unsafe {
            // `.`, `-`, and `+` all have the sixth bit set, so `| 0x20` does nothing.
            // For `A-Z`, `| 0x20` does lowercasing.
            // For `a-z`, `| 0x20` does nothing.
            // Because SchemeDetails::parse_input returned Ok, we know there are no other cases.
            // This lets us skip the ASCII checking overhead of [`str::make_ascii_lowercase`].
            // This is also the first time the bitpattern of `.` has *not* fucked me over.
            for b in value.to_mut().as_mut_vec() {
                *b |= 0x20;
            }
        }
    }

    Ok((changed, value, details))
}

/// Make a scheme from bytes.
/// # Errors
/// If the scheme is invalid, returns the error [`InvalidScheme`].
pub fn make_scheme_bytes<'a, T: Into<Cow<'a, [u8]>>>(value: T) -> Result<(bool, Cow<'a, str>, SchemeDetails), InvalidScheme> {
    let value = value.into();

    if !value.is_ascii() {
        Err(InvalidScheme)?;
    }

    make_scheme(unsafe {cow_bytes_to_str_unchecked(value)})
}
