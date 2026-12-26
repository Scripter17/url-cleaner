//! A URL crate that's better than the one provided by Servo.
//!
//! Licensed under the Affero General Public License V3 or later
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>
//!
//! # Better than `url`?
//!
//! Take, for example, Servo's `Host` type, which as I write this is defined as:
//!
//! ```
//! pub enum Host<S = String> {
//!     Domain(S),
//!     Ipv4(std::net::Ipv4Addr),
//!     Ipv6(std::net::Ipv6Addr),
//! }
//! ```
//!
//! This seems to correspond to the 3 types of hosts an `http`, `https`, `ws`, `wss`, or `ftp` URL can have,
//! but `Url::host` exists for `file` and non-special URLs too, for which the empty host and opaque hosts are returned in the `Domain` variant.
//!
//! Not only is there no validation when you construct a `Host::Domain`, you can't even trust Servo itself to not lie to you.
//!
//! If you want to ensure you actually have a domain host, you have to know it came directly from `Url::host`, check that the URL's scheme is special, and that the "domain" isn't the empty string.
//!
//! Better URL eliminates this nonsense by forcing you to deal with the reality of URLs:
//!
//! - [`Host`] is any of the 5 types of host.
//!
//! - [`FileHost`] is any of the 4 types of host a `file` URL can have.
//!
//! - [`SpecialNotFileHost`] is any of the 3 types of host a non-`file` special URL can have.
//!
//! - [`NonSpecialHost`] is any of the 3 types of host a non-special URL can have.
//!
//! - [`DomainHost`] is a domain host.
//!
//! - [`Ipv4Host`] is an IPv4 host.
//!
//! - [`Ipv6Host`] is an IPv6 host.
//!
//! - [`OpaqueHost`] is an opaque host.
//!
//! - [`EmptyHost`] is the empty host.
//!
//! When [`BetterUrl::host`] returns a [`DomainHost`], you know it's actually a domain host.
//!
//! ## Performance
//!
//! See [`better-url-bench`](https://github.com/Scripter17/url-cleaner/tree/main/better-url-bench) for performance details.
//!
//! TL;DR: It's near universally dramatically faster than Servo's URL crate (`url`) as of 2.5.9 and usually a respectable fraction the speed of Ada's URL crate (`ada-url`) as of a perelease version of 4.1.1.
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

#[expect(unused_imports, reason = "Used in docs.")]
use parts::*;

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
