//! [`BetterUrl::join_no_scheme`].

use crate::prelude::*;

impl BetterUrl {
    /// Join without a scheme.
    pub(super) fn join_bytes_no_scheme(&mut self, rest: &[u8]) -> Result<(), InvalidJoin> {
        match self.can_be_a_base() {
            true => match self.is_special() {
                true => match rest {
                    [b'/' | b'\\', b'/' | b'\\', ..] => *self = Self::after_scheme_bytes(self.scheme(), rest)?,
                    [b'/' | b'\\',               ..] => self.join_bytes_abs_pqf(rest)?,
                    _                                => self.join_bytes_rel_pqf(rest)?,
                },
                false => match rest {
                    [b'/', b'/', ..] => *self = Self::after_scheme_bytes(self.scheme(), rest)?,
                    [b'/',       ..] => self.join_bytes_abs_pqf(rest)?,
                    _                => self.join_bytes_rel_pqf(rest)?,
                },
            },
            false => {
                let fragment = rest.strip_prefix(b"#").ok_or(InvalidJoin::OpaqueUrlsCanOnlyJoinWithFragments)?;

                let truncate = match self.details.fragment_mark {
                    Some(x) => x.get() as usize,
                    None    => self.len(),
                };

                if truncate + 1 + fragment.len() > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let fragment = Fragment::new(fragment);

                unsafe {
                    self.serialization.modify(|x| {
                        x.truncate(truncate);

                        x.extend(["#", fragment.as_str()]);
                    })
                }

                self.details.fragment_mark = NonZero::new(truncate as u32);
            }
        }

        Ok(())
    }
}
