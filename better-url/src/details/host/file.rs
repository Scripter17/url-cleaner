//! [`FileHostDetails`].

use crate::prelude::*;

/// Details for a [`FileHost`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileHostDetails {
    /** [`DomainHostDetails`]. */ Domain(DomainHostDetails),
    /** [`Ipv4HostDetails`].   */ Ipv4  (Ipv4HostDetails  ),
    /** [`Ipv6HostDetails`].   */ Ipv6  (Ipv6HostDetails  ),
    /** [`EmptyHostDetails`].  */ Empty (EmptyHostDetails ),
}

impl FileHostDetails {
    /// Parse a [`FileHost`] literal.
    /// # Errors
    /// If `value` is not a valid [`FileHost`] literal, returns the error [`InvalidFileHost`].
    pub fn parse(value: &str) -> Result<Self, InvalidFileHost> {
        Ok(match value.as_bytes() {
            b""          => EmptyHostDetails.into(),
            b"localhost" => Err(InvalidFileHost)?,
            [b'[', ..]   => Ipv6HostDetails::parse(value)?.into(),
            _ => {
                let class = value.bytes().fold(0, |acc, b| acc | DOMAIN_BYTE_CLASS_DATA[b as usize]);

                if class & 0b0001_0101 != 0 {
                    Err(InvalidFileHost)?;
                }

                if class & 0b0000_0010 != 0 && make_cold(|| ends_in_a_number(value)) {
                    Ipv4HostDetails::parse(value)?.into()
                } else {
                    DomainHostDetails::parse_unchecked(value).into()
                }
            }
        })
    }

    /// Parse a [`FileHost`] literal.
    /// # Errors
    /// If `value` is not a valid [`FileHost`] literal, returns the error [`InvalidFileHost`].
    pub fn parse_bytes(value: &[u8]) -> Result<Self, InvalidFileHost> {
        Ok(match value {
            b""          => EmptyHostDetails.into(),
            b"localhost" => Err(InvalidFileHost)?,
            [b'[', ..]   => Ipv6HostDetails::parse_bytes(value)?.into(),
            _ => {
                let class = value.iter().fold(0, |acc, &b| acc | DOMAIN_BYTE_CLASS_DATA[b as usize]);

                if class & 0b0001_0101 != 0 {
                    Err(InvalidFileHost)?;
                }

                if class & 0b0000_0010 != 0 && make_cold(|| bytes_ends_in_a_number(value)) {
                    Ipv4HostDetails::parse(unsafe {str::from_utf8_unchecked(value)})?.into()
                } else {
                    DomainHostDetails::parse_unchecked(unsafe {str::from_utf8_unchecked(value)}).into()
                }
            }
        })
    }

    /** If it's [`Self::Domain`]. */ pub fn is_domain(self) -> bool {matches!(self, Self::Domain(_))}
    /** If it's [`Self::Ipv4`].   */ pub fn is_ipv4  (self) -> bool {matches!(self, Self::Ipv4  (_))}
    /** If it's [`Self::ipv6`].   */ pub fn is_ipv6  (self) -> bool {matches!(self, Self::Ipv6  (_))}
    /** If it's [`Self::Empty`].  */ pub fn is_empty (self) -> bool {matches!(self, Self::Empty (_))}

    /** The [`DomainHostDetails`]. */ pub fn domain(self) -> Option<DomainHostDetails> {self.try_into().ok()}
    /** The [`Ipv4HostDetails`].   */ pub fn ipv4  (self) -> Option<Ipv4HostDetails  > {self.try_into().ok()}
    /** The [`Ipv6HostDetails`].   */ pub fn ipv6  (self) -> Option<Ipv6HostDetails  > {self.try_into().ok()}
    /** The [`EmptyHostDetails`].  */ pub fn empty (self) -> Option<EmptyHostDetails > {self.try_into().ok()}
}

impl From<DomainHostDetails> for FileHostDetails {fn from(value: DomainHostDetails) -> Self {Self::Domain(value)}}
impl From<Ipv4HostDetails  > for FileHostDetails {fn from(value: Ipv4HostDetails  ) -> Self {Self::Ipv4  (value)}}
impl From<Ipv6HostDetails  > for FileHostDetails {fn from(value: Ipv6HostDetails  ) -> Self {Self::Ipv6  (value)}}
impl From<EmptyHostDetails > for FileHostDetails {fn from(value: EmptyHostDetails ) -> Self {Self::Empty (value)}}

impl From<std::net::IpAddr> for FileHostDetails {
    fn from(value: std::net::IpAddr) -> Self {
        match value {
            std::net::IpAddr::V4(x) => x.into(),
            std::net::IpAddr::V6(x) => x.into(),
        }
    }
}

impl From<std::net::Ipv4Addr> for FileHostDetails {fn from(value: std::net::Ipv4Addr) -> Self {Self::Ipv4(value.into())}}
impl From<std::net::Ipv6Addr> for FileHostDetails {fn from(value: std::net::Ipv6Addr) -> Self {Self::Ipv6(value.into())}}
