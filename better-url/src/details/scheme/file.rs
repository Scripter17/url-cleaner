//! [`FileSchemeDetails`].

use crate::prelude::*;

/// The details of the file scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct FileSchemeDetails;

impl FileSchemeDetails {
    /// Parse a file [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid file scheme literal, returns the error [`InvalidFileScheme`].
    #[inline]
    pub const fn parse(value: &str) -> Result<Self, InvalidFileScheme> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse a file [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid file scheme literal, returns the error [`InvalidFileScheme`].
    pub const fn parse_bytes(value: &[u8]) -> Result<Self, InvalidFileScheme> {
        match SpecialSchemeDetails::parse_bytes(value) {
            Ok(SpecialSchemeDetails::File(x)) => Ok(x),
            _                                 => Err(InvalidFileScheme),
        }
    }

    /// Parse a file [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid file scheme input, returns the error [`InvalidFileScheme`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert_eq!(FileSchemeDetails::parse_input("file").unwrap(), (false, FileSchemeDetails));
    /// assert_eq!(FileSchemeDetails::parse_input("FILE").unwrap(), (true , FileSchemeDetails));
    ///
    /// FileSchemeDetails::parse_input("http").unwrap_err();
    /// FileSchemeDetails::parse_input("HTTP").unwrap_err();
    ///
    /// FileSchemeDetails::parse_input("non-special").unwrap_err();
    /// FileSchemeDetails::parse_input("NON-SPECIAL").unwrap_err();
    /// ```
    #[inline]
    pub const fn parse_input(value: &str) -> Result<(bool, Self), InvalidFileScheme> {
        Self::parse_input_bytes(value.as_bytes())
    }

    /// Parse a file [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid file scheme input, returns the error [`InvalidFileScheme`].
    pub const fn parse_input_bytes(value: &[u8]) -> Result<(bool, Self), InvalidFileScheme> {
        match SpecialSchemeDetails::parse_input_bytes(value) {
            Ok((c, SpecialSchemeDetails::File(d))) => Ok((c, d)),
            _                                      => Err(InvalidFileScheme),
        }
    }

    /// The scheme as a [`str`].
    pub const fn as_str(self) -> &'static str {
        "file"
    }

    /// The [`SchemeType`].
    pub const fn r#type(self) -> SchemeType {
        SchemeType::File
    }
}

impl FromStr for FileSchemeDetails {
    type Err = InvalidFileScheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for FileSchemeDetails {
    type Error = InvalidFileScheme;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}
