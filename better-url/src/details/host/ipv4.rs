//! [`Ipv4HostDetails`].

use std::fmt::Write;

use crate::prelude::*;

/// Details for an [`Ipv4Host`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Ipv4HostDetails {
    /// The parsed [`Ipv4Addr`].
    pub parsed: Ipv4Addr,
}

impl Ipv4HostDetails {
    /// Parse an [`Ipv4Host`] literal.
    /// # Errors
    /// If `value` is not an [`Ipv4Host`] literal, returns the error [`InvalidIpv4Host`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// Ipv4HostDetails::parse("127.0.0.1").unwrap    ();
    /// Ipv4HostDetails::parse("127.1"    ).unwrap_err();
    /// ```
    pub fn parse(value: &str) -> Result<Self, InvalidIpv4Host> {
        let mut normalization_checker = NormalizationChecker::new(value);

        let ret = Self::parse_input(value)?;

        write!(normalization_checker, "{}", ret.parsed).map_err(|_| InvalidIpv4Host)?;

        if !normalization_checker.is_done() {
            Err(InvalidIpv4Host)?;
        }

        Ok(ret)
    }

    /// Parse an [`Ipv4Host`] literal.
    /// # Errors
    /// If `value` is not an [`Ipv4Host`] literal, returns the error [`InvalidIpv4Host`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// Ipv4HostDetails::parse_bytes(b"127.0.0.1").unwrap    ();
    /// Ipv4HostDetails::parse_bytes(b"127.1"    ).unwrap_err();
    /// ```
    pub fn parse_bytes(value: &[u8]) -> Result<Self, InvalidIpv4Host> {
        if !value.is_ascii() {
            Err(InvalidIpv4Host)?;
        }

        Self::parse(unsafe {str::from_utf8_unchecked(value)})
    }

    /// Parse an [`Ipv4Host`] input.
    /// # Errors
    /// If [`Ipv4Addr::from_str`] returns an error, returns the error [`InvalidIpv4Host`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// Ipv4HostDetails::parse_input("127.0.0.1").unwrap();
    /// Ipv4HostDetails::parse_input("127.1"    ).unwrap();
    /// ```
    pub fn parse_input(value: &str) -> Result<Self, InvalidIpv4Host> {
        Ok(Self {
            parsed: parse_ipv4_addr(value).ok_or(InvalidIpv4Host)?
        })
    }

    /// Parse an [`Ipv4Host`] input.
    /// # Errors
    /// If `value` is not an [`Ipv4Host`] literal, returns the error [`InvalidIpv4Host`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// Ipv4HostDetails::parse_input_bytes(b"127.0.0.1").unwrap();
    /// Ipv4HostDetails::parse_input_bytes(b"127.1"    ).unwrap();
    /// ```
    pub fn parse_input_bytes(value: &[u8]) -> Result<Self, InvalidIpv4Host> {
        if !value.is_ascii() {
            Err(InvalidIpv4Host)?;
        }

        Self::parse_input(unsafe {str::from_utf8_unchecked(value)})
    }

    /// [`Ipv4Addr::is_broadcast`].
    pub fn is_broadcast(self) -> bool {
        self.parsed.is_broadcast()
    }

    /// [`Ipv4Addr::is_documentation`].
    pub fn is_documentation(self) -> bool {
        self.parsed.is_documentation()
    }

    /// [`Ipv4Addr::is_link_local`].
    pub fn is_link_local(self) -> bool {
        self.parsed.is_link_local()
    }

    /// [`Ipv4Addr::is_loopback`].
    pub fn is_loopback(self) -> bool {
        self.parsed.is_loopback()
    }

    /// [`Ipv4Addr::is_multicast`].
    pub fn is_multicast(self) -> bool {
        self.parsed.is_multicast()
    }

    /// [`Ipv4Addr::is_private`].
    pub fn is_private(self) -> bool {
        self.parsed.is_private()
    }

    /// [`Ipv4Addr::is_unspecified`].
    pub fn is_unspecified(self) -> bool {
        self.parsed.is_unspecified()
    }
}



impl FromStr for Ipv4HostDetails {
    type Err = InvalidIpv4Host;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for Ipv4HostDetails {
    type Error = InvalidIpv4Host;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<&[u8]> for Ipv4HostDetails {
    type Error = InvalidIpv4Host;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::parse_bytes(value)
    }
}

impl From<Ipv4Addr> for Ipv4HostDetails {
    fn from(value: Ipv4Addr) -> Self {
        Self {parsed: value}
    }
}



impl TryFrom<HostDetails> for Ipv4HostDetails {
    type Error = HostDetails;

    fn try_from(value: HostDetails) -> Result<Self, Self::Error> {
        match value {
            HostDetails::Ipv4(details) => Ok (details),
            details                    => Err(details),
        }
    }
}

impl TryFrom<FileHostDetails> for Ipv4HostDetails {
    type Error = FileHostDetails;

    fn try_from(value: FileHostDetails) -> Result<Self, Self::Error> {
        match value {
            FileHostDetails::Ipv4(details) => Ok (details),
            details                        => Err(details),
        }
    }
}

impl TryFrom<SpecialNotFileHostDetails> for Ipv4HostDetails {
    type Error = SpecialNotFileHostDetails;

    fn try_from(value: SpecialNotFileHostDetails) -> Result<Self, Self::Error> {
        match value {
            SpecialNotFileHostDetails::Ipv4(details) => Ok (details),
            details                                  => Err(details),
        }
    }
}
