//! Constructors.

mod bytes;
mod str;

use crate::prelude::*;

impl BetterUrl {
    /// Construct from bytes.
    #[inline]
    pub(super) fn new_bytes(mut value: Cow<'_, [u8]>) -> Result<Self, InvalidUrl> {
        if let Ok(details) = UrlDetails::parse_bytes(&value) {
            return Ok(Self {
                serialization: unsafe {UrlString::new_unchecked(String::from_utf8_unchecked(value.into_owned()))},
                details: details.into(),
            });
        }

        canonize_parser_input_bytes(&mut value);

        let i = value.memchr(b':').ok_or(InvalidUrl::MissingScheme)?;

        let scheme = unsafe {value.get_unchecked(.. i       )};
        let rest   = unsafe {value.get_unchecked(   i + 1 ..)};

        Self::after_scheme_bytes(Scheme::new(scheme)?, rest)
    }

    /// Construct from a string.
    #[inline]
    pub(super) fn new_str(mut value: Cow<'_, str>) -> Result<Self, InvalidUrl> {
        if let Ok(details) = UrlDetails::parse(&value) {
            return Ok(Self {
                serialization: unsafe {UrlString::new_unchecked(value.into_owned())},
                details: details.into(),
            });
        }

        canonize_parser_input(&mut value);

        let i = value.memchr(b':').ok_or(InvalidUrl::MissingScheme)?;

        let scheme = unsafe {value.get_unchecked(.. i       )};
        let rest   = unsafe {value.get_unchecked(   i + 1 ..)};

        Self::after_scheme_str(Scheme::new(scheme)?, rest)
    }
}
