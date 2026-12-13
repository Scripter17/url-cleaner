//! [`NonSpecialSchemeDetails`].

use crate::prelude::*;

/// Details for a non-special scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct NonSpecialSchemeDetails;


impl NonSpecialSchemeDetails {
    /// Parse a non-special [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid non-special scheme literal, returns the error [`InvalidNonSpecialScheme`].
    #[inline]
    pub const fn parse(value: &str) -> Result<Self, InvalidNonSpecialScheme> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse a non-special [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid non-special scheme literal, returns the error [`InvalidNonSpecialScheme`].
    pub const fn parse_bytes(value: &[u8]) -> Result<Self, InvalidNonSpecialScheme> {
        match SchemeDetails::parse_bytes(value) {
            Ok(SchemeDetails::NonSpecial(x)) => Ok(x),
            _                                => Err(InvalidNonSpecialScheme),
        }
    }

    /// Parse a non-special [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid non-special scheme input, returns the error [`InvalidNonSpecialScheme`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// NonSpecialSchemeDetails::parse_input("file").unwrap_err();
    /// NonSpecialSchemeDetails::parse_input("FILE").unwrap_err();
    ///
    /// NonSpecialSchemeDetails::parse_input("https").unwrap_err();
    /// NonSpecialSchemeDetails::parse_input("HTTPS").unwrap_err();
    ///
    /// assert_eq!(NonSpecialSchemeDetails::parse_input("non-special").unwrap(), (false, NonSpecialSchemeDetails));
    /// assert_eq!(NonSpecialSchemeDetails::parse_input("NON-SPECIAL").unwrap(), (true , NonSpecialSchemeDetails));
    /// ```
    #[inline]
    pub const fn parse_input(value: &str) -> Result<(bool, Self), InvalidNonSpecialScheme> {
        Self::parse_input_bytes(value.as_bytes())
    }

    /// Parse a non-special [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid non-special scheme input, returns the error [`InvalidNonSpecialScheme`].
    pub const fn parse_input_bytes(value: &[u8]) -> Result<(bool, Self), InvalidNonSpecialScheme> {
        match SchemeDetails::parse_input_bytes(value) {
            Ok((c, SchemeDetails::NonSpecial(d))) => Ok((c, d)),
            _                                     => Err(InvalidNonSpecialScheme),
        }
    }

    /// The [`SchemeType`].
    pub const fn r#type(self) -> SchemeType {
        SchemeType::NonSpecial
    }
}



impl FromStr for NonSpecialSchemeDetails {
    type Err = InvalidNonSpecialScheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for NonSpecialSchemeDetails {
    type Error = InvalidNonSpecialScheme;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}
