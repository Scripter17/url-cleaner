//! Joining with a relative PQF.

use crate::prelude::*;

impl BetterUrl {
    /// Join with a relative PQF.
    pub(super) fn join_bytes_rel_pqf(&mut self, pqf: &[u8]) -> Result<(), InvalidJoin> {
        let (path, query, fragment) = split_pqf_bytes(pqf);

        let path = match self.scheme_type() {
            SchemeType::File => file_path_join_rel_bytes    (self.path_str().as_bytes(), path),
            _                => non_file_path_join_rel_bytes(self.path_str().as_bytes(), path),
        };

        match path {
            Some(path) => self.join_bytes_abs_pqf_parts(path, query, fragment),
            None       => self.join_bytes_qf_parts     (      query, fragment),
        }
    }

    /// Join with a relative PQF with parts.
    pub(super) fn join_bytes_qf_parts<'a, Q: Into<MaybeSpecialQuery<'a>> + Into<MaybeNonSpecialQuery<'a>>, F: Into<MaybeFragment<'a>>>(&mut self, query: Q, fragment: F) -> Result<(), InvalidJoin> {
        let query    = MaybeQuery   ::new(query   , self.query_type());
        let fragment = MaybeFragment::new(fragment                   );

        match (query.as_str(), fragment.as_str()) {
            (Some(query), Some(fragment)) => {
                let truncate = self.path_after();

                let len = truncate + 1 + query.len() + 1 + fragment.len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                unsafe {
                    self.serialization.modify(|x| {
                        x.truncate(truncate);

                        x.reserve(len - truncate);

                        x.extend_unchecked(["?", query, "#", fragment]);
                    });
                }

                self.details.query_mark    = NonZero::new(truncate as u32                     );
                self.details.fragment_mark = NonZero::new(truncate as u32 + 1 + query.len() as u32);

                debug_assert_eq!(len, self.len());
            },

            (Some(query), None) => {
                let truncate = self.path_after();

                let len = truncate + 1 + query.len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                unsafe {
                    self.serialization.modify(|x| {
                        x.truncate(truncate);

                        x.reserve(len - truncate);

                        x.extend_unchecked(["?", query]);
                    });
                }

                self.details.query_mark    = NonZero::new(truncate as u32);
                self.details.fragment_mark = None;

                debug_assert_eq!(len, self.len());
            },

            (None, Some(fragment)) => {
                let truncate = match self.details.fragment_mark {
                    Some(x) => x.get() as usize,
                    None    => self.len(),
                };

                let len = truncate + 1 + fragment.len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                unsafe {
                    self.serialization.modify(|x| {
                        x.truncate(truncate);

                        x.reserve(len - truncate);

                        x.extend_unchecked(["#", fragment]);
                    })
                }

                self.details.fragment_mark = NonZero::new(truncate as u32);

                debug_assert_eq!(len, self.len());
            },

            (None, None) => if let Some(truncate) = self.details.fragment_mark.take() {
                unsafe {
                    self.serialization.modify(|x| x.truncate(truncate.get() as usize));
                }
            }
        }

        Ok(())
    }
}
