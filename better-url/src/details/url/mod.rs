//! [`UrlDetails`].

use crate::prelude::*;

mod bytes;
mod str;

/// Details for a [`BetterUrl`].
///
/// Please note that [`BetterUrl`]s actually use [`DenseUrlDetails`] in order to save 8 bytes of stack space, but this is safe and easier to work with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct UrlDetails {
    /** The `:` marking the scheme.        */ pub scheme_mark   : u32,
    /** The `:` or `@` after the username. */ pub username_after: Option<NonZero<u32>>,
    /** The start of the host.             */ pub host_start    : Option<NonZero<u32>>,
    /** The `:` marking the port.          */ pub port_mark     : Option<NonZero<u32>>,
    /** The start of the path.             */ pub path_start    : u32,
    /** The `?` marking the query.         */ pub query_mark    : Option<NonZero<u32>>,
    /** The `#` marking the fragment.      */ pub fragment_mark : Option<NonZero<u32>>,
    /** The [`SchemeDetails`].             */ pub scheme        : SchemeDetails,
    /** The [`HostDetails`].               */ pub host          : Option<HostDetails>,
    /** The port.                          */ pub port          : u16,
}

impl FromStr for UrlDetails {
    type Err = InvalidUrlLiteral;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for UrlDetails {
    type Error = InvalidUrlLiteral;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<&[u8]> for UrlDetails {
    type Error = InvalidUrlLiteral;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::parse_bytes(value)
    }
}
