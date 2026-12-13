//! The [`Port`] and co.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it cannot have a userinfo or port.
    ///
    /// Specifically, if it has no host, the host is empty, or the scheme is `file`.
    pub fn cannot_have_userinfo_or_port(&self) -> bool {
        !self.has_host() || self.host_is_empty() || self.is_file()
    }

    /// If it has a port.
    pub fn has_port(&self) -> bool {
        self.details.port_mark.is_some()
    }

    /// The [`Range::start`] of the port.
    fn port_start(&self) -> Option<usize> {
        Some(self.details.port_mark?.get() as usize + 1)
    }

    /// The [`Range::end`] of the port.
    fn port_after(&self) -> Option<usize> {
        if self.details.port_mark.is_some() {
            Some(self.details.path_start as usize)
        } else {
            None
        }
    }

    /// The [`Range`] of the port.
    fn port_range(&self) -> Option<Range<usize>> {
        Some(self.port_start()? .. self.port_after()?)
    }

    /// The port as a [`u16`].
    pub fn port_num(&self) -> Option<u16> {
        match self.has_port() {
            true  => Some(self.details.port),
            false => None,
        }
    }

    /// The port as a [`str`].
    pub fn port_str(&self) -> Option<&'a str> {
        Some(unsafe {self.serialization.get_unchecked(self.port_range()?)})
    }

    /// The [`MaybePort`].
    pub fn port(&self) -> MaybePort {
        unsafe {
            MaybePort::from_parts(self.port_str().zip(self.port_num()))
        }
    }
}
