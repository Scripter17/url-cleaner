//! Parsing from strings.

use crate::prelude::*;

mod file;
mod special_not_file;
mod non_special;

impl UrlDetails {
    /// Parse and get details for a URL literal.
    /// # Errors
    /// If `value` is not a valid URL literal, returns the error [`InvalidUrlLiteral`].
    pub fn parse(value: &str) -> Result<Self, InvalidUrlLiteral> {
        if value.len() > u32::MAX as usize {
            Err(InvalidUrlLiteral)?;
        }

        let i = value.memchr(b':').ok_or(InvalidUrlLiteral)?;

        let scheme = unsafe {value.get_unchecked(.. i       )};
        let rest   = unsafe {value.get_unchecked(   i + 1 ..)};

        let scheme_details = SchemeDetails::parse(scheme).map_err(|_| InvalidUrlLiteral)?;

        match scheme_details {
            SchemeDetails::Special   (SpecialSchemeDetails::File          (scheme_details)) => Self::parse_file            (value, scheme_details, rest),
            SchemeDetails::Special   (SpecialSchemeDetails::SpecialNotFile(scheme_details)) => Self::parse_special_not_file(value, scheme_details, rest),
            SchemeDetails::NonSpecial(                                     scheme_details ) => Self::parse_non_special     (value, scheme_details, rest),
        }
    }
}
