//! [`BetterUrl::join_scheme`].

use crate::prelude::*;

impl BetterUrl {
    /// Join with a scheme.
    pub(super) fn join_bytes_scheme(&mut self, scheme: Scheme<'_>, rest: &[u8]) -> Result<(), InvalidJoin> {
        if self.is_special() && self.scheme() == scheme {
            match rest {
                [b'/' | b'\\', b'/' | b'\\', ..] => *self = Self::after_scheme_bytes(self.scheme(), rest)?,
                [b'/' | b'\\',               ..] => self.join_bytes_abs_pqf(rest)?,
                _                                => self.join_bytes_rel_pqf(rest)?,
            }
        } else {
            *self = Self::after_scheme_bytes(scheme, rest)?;
        }

        Ok(())
    }
}
