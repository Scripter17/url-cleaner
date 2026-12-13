//! Non-special.

use crate::prelude::*;

mod host;
mod path;
mod opaque_path;

impl UrlDetails {
    /// Parse a non-special URL.
    #[inline(never)]
    pub(super) fn parse_non_special_bytes(value: &[u8], scheme_details: NonSpecialSchemeDetails, rest: &[u8]) -> Result<Self, InvalidUrlLiteral> {
        match rest {
            [b'/', b'/', rest @ ..]  => Self::parse_non_special_host_bytes       (value, scheme_details, rest),
            [b'/',              ..]  => Self::parse_non_special_path_bytes       (value, scheme_details, rest),
            _                        => Self::parse_non_special_opaque_path_bytes(value, scheme_details, rest),
        }
    }
}
