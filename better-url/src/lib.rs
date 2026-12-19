//! A URL crate that's better than the one provided by Servo.
//!
//! Licensed under the Affero General Public License V3 or later
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>
//!
//! ## Performance
//!
//! See [`better-url-bench`](https://github.com/Scripter17/url-cleaner/tree/main/better-url-bench) for performance details.
//!
//! TL;DR: It's near universally faster than Servo's URL crate (`url` as of 2.5.9) and usually a respectable fraction the speed of Ada's URL crate (`ada-url` as of 4.1.1).
//!
//! ## Parsing from bytes
//!
//! Sometimes checking that a byte slice input is valid UTF-8 is a big performance hit, so [`BetterUrl`] and all the [`parts`] types allow constructing them directly from bytes.
//!
//! This doesn't allow malicious inputs to access any invalid states. Every non-error output of parsing a bytes input could've been reached by just passing in that output.
//!
//! ```
//! use better_url::prelude::*;
//!
//! assert_eq!(Ipv4Host::new(b"127.0.0.%E2\x91%A0").unwrap(), "127.0.0.1");
//!
//! assert_eq!(SpecialQuery::new(b"\xFF"), "%FF");
//!
//! assert_eq!(BetterUrl::new(b"https://example.com/\xFF?\xFF#\xFF").unwrap(), "https://example.com/%FF?%FF#%FF");
//! ```

mod url;
mod ref_url;
pub mod parts;
pub mod details;
pub mod errors;
pub mod util;

pub use url::*;
pub use ref_url::*;

#[cfg(test)]
mod tests;

/// Prelude module for importing everything here better.
pub mod prelude {
    pub use super::url::*;
    pub use super::ref_url::*;
    pub use super::parts::*;
    pub use super::details::*;
    pub use super::errors::*;
    pub(crate) use super::util::*;

    pub(crate) use std::borrow::{Borrow, BorrowMut, Cow};
    pub(crate) use std::ops::{Range, Bound, RangeBounds};
    pub(crate) use std::cmp::Ordering;
    pub(crate) use std::hash::{Hash, Hasher};
    pub(crate) use std::fmt::{Display, Formatter};
    pub(crate) use std::str::FromStr;
    pub(crate) use std::num::NonZero;
    pub(crate) use std::net::{Ipv4Addr, Ipv6Addr, IpAddr};
    #[cfg(any(feature = "serde", test))]
    pub(crate) use serde::{Deserialize, de::{Deserializer, Error as _}};
    #[cfg(feature = "serde")]
    pub(crate) use serde::{Serialize, ser::Serializer, de::Visitor};
    pub(crate) use fearless_simd::{Level, dispatch, prelude::*};
    pub(crate) use fearless_simd_macros::simd;
}
