//! Fqddot stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain FQDdot.
    pub fn has_fqddot(&self) -> bool {
        self.domain_details().is_some_and(DomainHostDetails::is_fqdn)
    }

    /// If the host is a fully qualified domain name.
    pub fn is_fqdn(&self) -> bool {
        self.domain_details().is_some_and(DomainHostDetails::is_fqdn)
    }


    /// The [`Range`] of the domain FQDdot.
    fn domain_fqddot_thing(&self) -> Option<Range<usize>> {
        let ha = self.host_after    ()?;
        let dd = self.domain_details()?;

        match dd.is_fqdn() {
            false => None,
            true  => Some(ha - 1 .. ha),
        }
    }

    /// The FQDDot as a [`str`].
    pub fn fqddot_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_fqddot_thing()?)})
    }
}
