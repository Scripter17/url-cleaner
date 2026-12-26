//! [`OpaqueHostDetails`].

use crate::prelude::*;

/// Details for an [`OpaqueHost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct OpaqueHostDetails;

impl OpaqueHostDetails {
    /// Parse an [`OpaqueHost`] literal.
    /// # Errors
    /// If the host is an invalid opaque host, returns the error [`InvalidOpaqueHost`].
    pub fn parse(value: &str) -> Result<Self, InvalidOpaqueHost> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse an [`OpaqueHost`] literal.
    /// # Errors
    /// If the host is an invalid opaque host, returns the error [`InvalidOpaqueHost`].
    pub fn parse_bytes(value: &[u8]) -> Result<Self, InvalidOpaqueHost> {
        if value.is_empty() {
            Err(InvalidOpaqueHost)?;
        }

        if value.iter().any(|&b| FORBIDDEN_OPAQUE_HOST_LITERAL.contains(b)) {
            Err(InvalidOpaqueHost)?;
        }

        Ok(Self)
    }

    /// Parse an [`OpaqueHost`] input.
    /// # Errors
    /// If the host is an invalid opaque host, returns the error [`InvalidOpaqueHost`].
    pub fn parse_input(value: &str) -> Result<Self, InvalidOpaqueHost> {
        Self::parse_input_bytes(value.as_bytes())
    }

    /// Parse an [`OpaqueHost`] input.
    /// # Errors
    /// If the host is an invalid opaque host, returns the error [`InvalidOpaqueHost`].
    pub fn parse_input_bytes(value: &[u8]) -> Result<Self, InvalidOpaqueHost> {
        if value.is_empty() {
            Err(InvalidOpaqueHost)?;
        }

        if value.iter().any(|&b| FORBIDDEN_HOST_INPUT.contains(b)) {
            Err(InvalidOpaqueHost)?;
        }

        Ok(Self)
    }
}



impl FromStr for OpaqueHostDetails {
    type Err = InvalidOpaqueHost;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for OpaqueHostDetails {
    type Error = InvalidOpaqueHost;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<&[u8]> for OpaqueHostDetails {
    type Error = InvalidOpaqueHost;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::parse_bytes(value)
    }
}



impl TryFrom<HostDetails> for OpaqueHostDetails {
    type Error = HostDetails;

    fn try_from(value: HostDetails) -> Result<Self, Self::Error> {
        match value {
            HostDetails::Opaque(details) => Ok (details),
            details                      => Err(details),
        }
    }
}

impl TryFrom<NonSpecialHostDetails> for OpaqueHostDetails {
    type Error = NonSpecialHostDetails;

    fn try_from(value: NonSpecialHostDetails) -> Result<Self, Self::Error> {
        match value {
            NonSpecialHostDetails::Opaque(details) => Ok (details),
            details                                => Err(details)
        }
    }
}
