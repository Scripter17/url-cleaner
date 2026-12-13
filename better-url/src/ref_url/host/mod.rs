//! Host stuff.

use crate::prelude::*;

mod and_port;
mod domain;

impl<'a> RefBetterUrl<'a> {
    /// If it has a host.
    pub fn has_host(&self) -> bool {
        self.details.host_start.is_some()
    }

    /// The [`Range::start`] of the host.
    fn host_start(&self) -> Option<usize> {
        Some(self.details.host_start?.get() as usize)
    }

    /// The [`Range::end`] of the host.
    pub(crate) fn host_after(&self) -> Option<usize> {
        if self.details.host_start.is_some() {
            Some(self.details.port_mark.map_or(self.details.path_start, NonZero::get) as usize)
        } else {
            None
        }
    }

    /// The [`Range`] of the host.
    fn host_range(&self) -> Option<Range<usize>> {
        Some(self.host_start()? .. self.host_after()?)
    }



    /// The host as a [`str`].
    pub fn host_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.host_range()?)})
    }

    /// The [`Host`].
    pub fn host(&self) -> Option<Host<'a>> {
        unsafe {Some(Host::from_parts(self.host_str()?, self.host_details()?))}
    }



    /** The [`HostDetails`].       */ pub fn host_details       (&self) -> Option<HostDetails      > {self.details.host_details  ()}
    /** The [`DomainHostDetails`]. */ pub fn domain_details     (&self) -> Option<DomainHostDetails> {self.details.domain_details()}
    /** The [`Ipv4HostDetails`].   */ pub fn ipv4_details       (&self) -> Option<Ipv4HostDetails  > {self.details.ipv4_details  ()}
    /** The [`Ipv6HostDetails`].   */ pub fn ipv6_details       (&self) -> Option<Ipv6HostDetails  > {self.details.ipv6_details  ()}
    /** The [`OpaqueHostDetails`]. */ pub fn opaque_host_details(&self) -> Option<OpaqueHostDetails> {self.details.opaque_details()}
    /** The [`EmptyHostDetails`].  */ pub fn empty_host_details (&self) -> Option<EmptyHostDetails > {self.details.empty_details ()}

    /** If the host is [`DomainHost`]. */ pub fn host_is_domain(&self) -> bool {self.details.host_is_domain()}
    /** If the host is [`Ipv4Host`].   */ pub fn host_is_ipv4  (&self) -> bool {self.details.host_is_ipv4  ()}
    /** If the host is [`Ipv6Host`].   */ pub fn host_is_ipv6  (&self) -> bool {self.details.host_is_ipv6  ()}
    /** If the host is [`OpaqueHost`]. */ pub fn host_is_opaque(&self) -> bool {self.details.host_is_opaque()}
    /** If the host is [`EmptyHost`].  */ pub fn host_is_empty (&self) -> bool {self.details.host_is_empty ()}
}
