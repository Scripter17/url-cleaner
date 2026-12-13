//! HostPort.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// The host and port.
    ///
    /// Basically only used by [`Self::canon_get_host`].
    pub fn host_port_str(&self) -> Option<&'a str> {
        Some(unsafe {self.serialization.get_unchecked(self.details.host_start?.get() as usize .. self.details.path_start as usize)})
    }
}
