//! [`BetterUrl::join_scheme`].

use crate::prelude::*;

impl BetterUrl {
    /// Join with a scheme.
    pub(super) fn join_bytes_new_scheme(&self, scheme: Scheme<'_>, rest: &[u8]) -> Result<Self, InvalidJoin> {
        Ok(if self.is_special() && self.scheme() == scheme {
            match rest {
                [b'/' | b'\\', b'/' | b'\\', ..] => Self::after_scheme_bytes(self.scheme(), rest)?,
                [b'/' | b'\\',               ..] => self.join_bytes_new_abs_pqf(rest)?,
                _                                => self.join_bytes_new_rel_pqf(rest)?,
            }
        } else {
            Self::after_scheme_bytes(scheme, rest)?
        })
    }
}
