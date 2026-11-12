//! [`StringLocation`].

use std::ops::Bound;

use crate::prelude::*;

/// Search for a substring.
///
/// Defaults to [`Self::Anywhere`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash, Suitability)]
#[serde(deny_unknown_fields)]
pub enum StringLocation {
    /// Satisfied if the needle exists anywhere in the haystack.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(StringLocation::Anywhere.check("abc", "a").unwrap());
    /// assert!(StringLocation::Anywhere.check("cba", "a").unwrap());
    /// assert!(StringLocation::Anywhere.check("bca", "a").unwrap());
    /// ```
    #[default]
    Anywhere,
    /// Satisfied if the haystack begins with the needle.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!( StringLocation::Start.check("abc", "a").unwrap());
    /// assert!(!StringLocation::Start.check("cac", "a").unwrap());
    /// assert!(!StringLocation::Start.check("bca", "a").unwrap());
    /// ```
    Start,
    /// Satisfied if the haystack ends with the needle.
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(!StringLocation::End.check("abc", "a").unwrap());
    /// assert!(!StringLocation::End.check("cac", "a").unwrap());
    /// assert!( StringLocation::End.check("bca", "a").unwrap());
    /// ```
    End,
    /// Satisfied if the needle starts at the specified location in the haystack.
    /// # Errors
    /// If the specified index is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(!StringLocation::StartsAt(0).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::StartsAt(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::StartsAt(2).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::StartsAt(3).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::StartsAt(4).check("#abc#", "abc").unwrap());
    /// ```
    StartsAt(isize),
    /// Satisfied if the needle ends at the specified location in the haystack.
    /// # Errors
    /// If the specified index is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(!StringLocation::EndsAt(0).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::EndsAt(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::EndsAt(2).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::EndsAt(3).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::EndsAt(4).check("#abc#", "abc").unwrap());
    /// ```
    EndsAt(isize),
    /// Satisfied if the haystack contains the needle at or after the specified index.
    /// # Errors
    /// If the specified index is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!( StringLocation::AtOrAfter(0).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::AtOrAfter(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::AtOrAfter(2).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::AtOrAfter(3).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::AtOrAfter(4).check("#abc#", "abc").unwrap());
    /// ```
    AtOrAfter(isize),
    /// Satisfied if the haystack contains the needle before or at the specified index.
    /// # Errors
    /// If the specified index is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(!StringLocation::BeforeOrAt(0).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::BeforeOrAt(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::BeforeOrAt(2).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::BeforeOrAt(3).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::BeforeOrAt(4).check("#abc#", "abc").unwrap());
    /// ```
    BeforeOrAt(isize),
    /// Satisfied if the haystack contains the needle after the specified index.
    /// # Errors
    /// If the specified range is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!( StringLocation::After(0).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::After(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::After(2).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::After(3).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::After(4).check("#abc#", "abc").unwrap());
    /// ```
    After(isize),
    /// Satisfied if the haystack contains the needle before the specified index.
    /// # Errors
    /// If the specified range is either out of bounds or doesn't fall on UTF-8 character boundaries, returns the error [`StringLocationError::InvalidIndex`].
    /// # Examples
    /// ```
    /// use url_cleaner_engine::prelude::*;
    ///
    /// assert!(!StringLocation::Before(0).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::Before(1).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::Before(2).check("#abc#", "abc").unwrap());
    /// assert!(!StringLocation::Before(3).check("#abc#", "abc").unwrap());
    /// assert!( StringLocation::Before(4).check("#abc#", "abc").unwrap());
    /// ```
    Before(isize),
}

impl StringLocation {
    /// Checks if `needle` occurs in `haystack` at the specified location.
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    pub fn check(self, haystack: &str, needle: &str) -> Result<bool, StringLocationError> {
        Ok(match self {
            Self::Anywhere => haystack.contains(needle),

            Self::Start         => haystack.starts_with(needle),
            Self::StartsAt  (x) => haystack.get((Bound::Included(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?), Bound::Unbounded)).ok_or(StringLocationError::InvalidSlice)?.starts_with(needle),
            Self::AtOrAfter (x) => haystack.get((Bound::Included(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?), Bound::Unbounded)).ok_or(StringLocationError::InvalidSlice)?.contains   (needle),
            Self::After     (x) => haystack.get((Bound::Excluded(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?), Bound::Unbounded)).ok_or(StringLocationError::InvalidSlice)?.contains   (needle),

            Self::End           => haystack.ends_with(needle),
            Self::EndsAt    (x) => haystack.get((Bound::Unbounded, Bound::Included(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?))).ok_or(StringLocationError::InvalidSlice)?.ends_with  (needle),
            Self::BeforeOrAt(x) => haystack.get((Bound::Unbounded, Bound::Included(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?))).ok_or(StringLocationError::InvalidSlice)?.contains   (needle),
            Self::Before    (x) => haystack.get((Bound::Unbounded, Bound::Excluded(neg_index(x, haystack.len()).ok_or(StringLocationError::InvalidIndex)?))).ok_or(StringLocationError::InvalidSlice)?.contains   (needle),
        })
    }
}
