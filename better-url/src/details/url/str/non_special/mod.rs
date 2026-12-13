//! Non-special.

use crate::prelude::*;

mod host;
mod path;
mod opaque_path;

impl UrlDetails {
    /// Parse a non-special URL.
    #[inline(never)]
    pub(super) fn parse_non_special(value: &str, scheme_details: NonSpecialSchemeDetails, rest: &str) -> Result<Self, InvalidUrlLiteral> {
        match *rest.as_bytes() {
            [b'/', b'/', ..]  => Self::parse_non_special_host       (value, scheme_details, &rest[2..]),
            [b'/',       ..]  => Self::parse_non_special_path       (value, scheme_details, rest),
            _                 => Self::parse_non_special_opaque_path(value, scheme_details, rest),
        }
    }
}
