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

/// Call `f` with the `cold` attribute.
#[cold]
pub(crate) fn make_cold<F: FnOnce() -> T, T>(f: F) -> T {
    f()
}
