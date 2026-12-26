//! [`NormalizationChecker`].

use crate::prelude::*;

/// A slightly wonky [`std::fmt::Write`] that returns an error when the written strings differ from the input string.
/// # Examples
/// ```
/// use std::fmt::Write;
/// 
/// use better_url::util::*;
///
/// let mut x = NormalizationChecker::new("abc123def");
///
/// write!(x, "abc").unwrap();
/// write!(x, "123").unwrap();
///
/// assert!(!x.is_done());
///
/// write!(x, "def").unwrap();
///
/// assert!(x.is_done());
///
/// write!(x, "").unwrap();
///
/// write!(x, "456").unwrap_err();
///
/// let mut x = NormalizationChecker::new("abc123def");
///
/// write!(x, "123").unwrap_err();
/// write!(x, "abc").unwrap();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NormalizationChecker<'a> {
    /// The value.
    value: &'a str,
    /// The current index.
    i: usize,
}

impl<'a> NormalizationChecker<'a> {
    /// Make a new [`Self`].
    pub fn new(value: &'a str) -> Self {
        Self {value, i: 0}
    }

    /// If it's done.
    pub fn is_done(self) -> bool {
        self.i == self.value.len()
    }
}

impl<'a> std::fmt::Write for NormalizationChecker<'a> {
    fn write_str(&mut self, s: &str) -> Result<(), std::fmt::Error> {
        if self.value.as_bytes().get(self.i .. self.i + s.len()) == Some(s.as_bytes()) {
            self.i += s.len();
            Ok(())
        } else {
            Err(std::fmt::Error)
        }
    }
}
