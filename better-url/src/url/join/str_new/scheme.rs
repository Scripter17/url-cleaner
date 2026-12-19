//! [`BetterUrl::join_scheme`].

use crate::prelude::*;

impl BetterUrl {
    /// Join with a scheme.
    pub(super) fn join_new_scheme(&self, scheme: Scheme<'_>, rest: &str) -> Result<Self, InvalidJoin> {
        Ok(if self.is_special() && self.scheme() == scheme {
            match rest.as_bytes() {
                [b'/' | b'\\', b'/' | b'\\', ..] => Self::after_scheme_str(self.scheme(), rest)?,
                [b'/' | b'\\',               ..] => self.join_new_abs_pqf(rest)?,
                _                                => self.join_new_rel_pqf(rest)?,
            }
        } else {
            Self::after_scheme_str(scheme, rest)?
        })
    }
}
