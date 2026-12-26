//! [`EmptyHostDetails`].

use crate::prelude::*;

/// Details for the [`EmptyHost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct EmptyHostDetails;

impl EmptyHostDetails {
    /// Parse the [`EmptyHost`] literal.
    /// # Errors
    /// If `value` isn't empty, returns the error [`InvalidEmptyHost`].
    pub fn parse(value: &str) -> Result<Self, InvalidEmptyHost> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse the [`EmptyHost`] literal.
    /// # Errors
    /// If `value` isn't empty, returns the error [`InvalidEmptyHost`].
    pub fn parse_bytes(value: &[u8]) -> Result<Self, InvalidEmptyHost> {
        if !value.is_empty() {
            Err(InvalidEmptyHost)?;
        }

        Ok(Self)
    }

    /// Parse the [`EmptyHost`] input.
    /// # Errors
    /// If `value` isn't empty, returns the error [`InvalidEmptyHost`].
    pub fn parse_input(value: &str) -> Result<Self, InvalidEmptyHost> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse the [`EmptyHost`] input.
    /// # Errors
    /// If `value` isn't empty, returns the error [`InvalidEmptyHost`].
    pub fn parse_input_bytes(value: &[u8]) -> Result<Self, InvalidEmptyHost> {
        if !value.is_empty() {
            Err(InvalidEmptyHost)?;
        }

        Ok(Self)
    }
}



impl FromStr for EmptyHostDetails {
    type Err = InvalidEmptyHost;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for EmptyHostDetails {
    type Error = InvalidEmptyHost;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<&[u8]> for EmptyHostDetails {
    type Error = InvalidEmptyHost;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::parse_bytes(value)
    }
}



impl TryFrom<HostDetails> for EmptyHostDetails {
    type Error = HostDetails;

    fn try_from(value: HostDetails) -> Result<Self, Self::Error> {
        match value {
            HostDetails::Empty(details) => Ok (details),
            details                     => Err(details),
        }
    }
}

impl TryFrom<FileHostDetails> for EmptyHostDetails {
    type Error = FileHostDetails;

    fn try_from(value: FileHostDetails) -> Result<Self, Self::Error> {
        match value {
            FileHostDetails::Empty(details) => Ok (details),
            details                         => Err(details),
        }
    }
}

impl TryFrom<NonSpecialHostDetails> for EmptyHostDetails {
    type Error = NonSpecialHostDetails;

    fn try_from(value: NonSpecialHostDetails) -> Result<Self, Self::Error> {
        match value {
            NonSpecialHostDetails::Empty(details) => Ok (details),
            details                               => Err(details),
        }
    }
}
