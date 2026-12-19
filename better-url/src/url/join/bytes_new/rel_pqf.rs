//! Joining with a relative PQF.

use crate::prelude::*;

impl BetterUrl {
    /// Join with a relative PQF.
    pub(super) fn join_bytes_new_rel_pqf(&self, pqf: &[u8]) -> Result<Self, InvalidJoin> {
        let (path, query, fragment) = split_pqf_bytes(pqf);

        let path = match self.scheme_type() {
            SchemeType::File => file_path_join_rel_bytes    (self.path_str().as_bytes(), path),
            _                => non_file_path_join_rel_bytes(self.path_str().as_bytes(), path),
        };

        match path {
            Some(path) => self.join_bytes_new_abs_pqf_parts(path, query, fragment),
            None       => self.join_bytes_new_qf_parts     (      query, fragment),
        }
    }

    /// Join with a relative PQF with parts.
    pub(super) fn join_bytes_new_qf_parts<'a, Q: Into<MaybeSpecialQuery<'a>> + Into<MaybeNonSpecialQuery<'a>>, F: Into<MaybeFragment<'a>>>(&self, query: Q, fragment: F) -> Result<Self, InvalidJoin> {
        let query    = MaybeQuery   ::new(query   , self.query_type());
        let fragment = MaybeFragment::new(fragment                   );

        Ok(match (query.as_str(), fragment.as_str()) {
            (Some(query), Some(fragment)) => {
                let truncate = self.path_after();

                let len = truncate + 1 + query.len() + 1 + fragment.len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let mut serialization = UrlString::with_capacity(len as u32);
                let mut details       = self.details;

                unsafe {
                    serialization.modify(|x| x.extend_unchecked([self.as_str().get_unchecked(..truncate), "?", query, "#", fragment]));
                }

                details.query_mark    = NonZero::new(truncate as u32                     );
                details.fragment_mark = NonZero::new(truncate as u32 + 1 + query.len() as u32);

                unsafe {
                    Self::from_parts(serialization, details)
                }
            },

            (Some(query), None) => {
                let truncate = self.path_after();

                let len = truncate + 1 + query.len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let mut serialization = UrlString::with_capacity(len as u32);
                let mut details       = self.details;

                unsafe {
                    serialization.modify(|x| x.extend_unchecked([self.as_str().get_unchecked(..truncate), "?", query]));
                }

                details.query_mark    = NonZero::new(truncate as u32);
                details.fragment_mark = None;

                unsafe {
                    Self::from_parts(serialization, details)
                }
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

                let mut serialization = UrlString::with_capacity(len as u32);
                let mut details       = self.details;

                unsafe {
                    serialization.modify(|x| x.extend_unchecked([self.as_str().get_unchecked(..truncate), "#", fragment]))
                }

                details.fragment_mark = NonZero::new(truncate as u32);

                unsafe {
                    Self::from_parts(serialization, details)
                }
            },

            (None, None) => {
                let mut ret = self.clone();

                if let Some(truncate) = ret.details.fragment_mark.take() {
                    unsafe {
                        ret.serialization.modify(|x| x.truncate(truncate.get() as usize));
                    }
                }

                ret
            }
        })
    }
}
