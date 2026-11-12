//! HostPort.

use crate::prelude::*;

impl BetterUrl {
    /// The host and port.
    ///
    /// Basically only used by [`Self::canon_get_host`].
    pub fn host_port_str(&self) -> Option<&str> {
        Some(unsafe {self.serialization.get_unchecked(self.details.host_start?.get() as usize .. self.details.path_start as usize)})
    }

    /// Set the host and, if `port` is [`Some`], the port.
    ///
    /// Basically only used by [`Self::canon_set_host`].
    /// # Errors
    /// If [`Self::set_host`] returns an error, that error is returned.
    ///
    /// If [`Self::set_port`] returns an error, that error is returned.
    pub fn set_host_port<'a, H: TryInto<FileHost<'a>> + TryInto<SpecialNotFileHost<'a>> + TryInto<NonSpecialHost<'a>>, P: TryInto<MaybePort>>(&mut self, host: H, port: Option<P>) -> Result<(), SetHostPortError> {
        self.set_host(host)?;

        if let Some(port) = port {
            self.set_port(port)?;
        }

        Ok(())
    }
}
