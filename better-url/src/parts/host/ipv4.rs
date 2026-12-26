//! [`Ipv4Host`].

use crate::prelude::*;

/// An IPv4 host.
#[derive(Debug, Clone)]
pub struct Ipv4Host<'a> {
    /// The host string.
    host: Cow<'a, str>,
    /// The [`Ipv4HostDetails`].
    details: Ipv4HostDetails
}

impl<'a> Ipv4Host<'a> {
    /// Make a new [`Self`] with zero validity checks.
    /// # Safety
    /// `value` must be a valid IPv4 host literal and `details` must be its [`Ipv4HostDetails`].
    pub unsafe fn from_parts<T: Into<Cow<'a, str>>>(value: T, details: Ipv4HostDetails) -> Self {
        Self {
            host: value.into(),
            details,
        }
    }

    /// The host as a [`str`].
    pub fn as_str(&self) -> &str {
        &self.host
    }

    /// The [`Ipv4Addr`].
    pub fn as_addr(&self) -> Ipv4Addr {
        self.details.parsed
    }

    /// The [`Ipv4HostDetails`].
    pub fn details(&self) -> Ipv4HostDetails {
        self.details
    }

    /// Unwrap into the host and details.
    pub fn into_parts(self) -> (Cow<'a, str>, Ipv4HostDetails) {
        (self.host, self.details)
    }



    /// Turn into an owned [`Self`].
    pub fn into_owned(self) -> Ipv4Host<'static> {
        Ipv4Host {
            host: self.host.into_owned().into(),
            details: self.details
        }
    }

    /// Make a borrowing [`Self`].
    pub fn borrowed(&self) -> Ipv4Host<'_> {
        Ipv4Host {
            host: Cow::Borrowed(&self.host),
            details: self.details
        }
    }
}



impl<'a> TryFrom<Cow<'a, str>> for Ipv4Host<'a> {
    type Error = InvalidIpv4Host;

    fn try_from(value: Cow<'a, str>) -> Result<Self, Self::Error> {
        let (_, value, details) = make_ipv4_host(value)?;

        Ok(unsafe {
            Self::from_parts(value, details)
        })
    }
}

impl<'a> TryFrom<Cow<'a, [u8]>> for Ipv4Host<'a> {
    type Error = InvalidIpv4Host;

    fn try_from(value: Cow<'a, [u8]>) -> Result<Self, Self::Error> {
        let (_, value, details) = make_ipv4_host_bytes(value)?;

        Ok(unsafe {
            Self::from_parts(value, details)
        })
    }
}



impl<'a> TryFrom<Host<'a>> for Ipv4Host<'a> {
    type Error = Host<'a>;

    fn try_from(value: Host<'a>) -> Result<Self, Self::Error> {
        if let Host::Ipv4(x) = value {
            Ok(x)
        } else {
            Err(value)
        }
    }
}

impl<'a> TryFrom<FileHost<'a>> for Ipv4Host<'a> {
    type Error = FileHost<'a>;

    fn try_from(value: FileHost<'a>) -> Result<Self, Self::Error> {
        if let FileHost::Ipv4(x) = value {
            Ok(x)
        } else {
            Err(value)
        }
    }
}

impl<'a> TryFrom<SpecialNotFileHost<'a>> for Ipv4Host<'a> {
    type Error = SpecialNotFileHost<'a>;

    fn try_from(value: SpecialNotFileHost<'a>) -> Result<Self, Self::Error> {
        if let SpecialNotFileHost::Ipv4(x) = value {
            Ok(x)
        } else {
            Err(value)
        }
    }
}

impl<'a> TryFrom<NonSpecialHost<'a>> for Ipv4Host<'a> {
    type Error = NonSpecialHost<'a>;

    fn try_from(value: NonSpecialHost<'a>) -> Result<Self, Self::Error> {
        Err(value)
    }
}



impl From<Ipv4Addr> for Ipv4Host<'static> {
    fn from(value: Ipv4Addr) -> Self {
        Self {
            host: value.to_string().into(),
            details: value.into()
        }
    }
}



impl PartialEq<Ipv4Addr> for Ipv4Host<'_> {
    fn eq(&self, other: &Ipv4Addr) -> bool {
        self.details.parsed == *other
    }
}

impl PartialEq<Ipv4Host<'_>> for Ipv4Addr {
    fn eq(&self, other: &Ipv4Host<'_>) -> bool {
        other == self
    }
}
