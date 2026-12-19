//! Joining with an absolute PQF.

use crate::prelude::*;

impl BetterUrl {
    /// Join with an absolute PQF.
    pub(super) fn join_bytes_new_abs_pqf(&self, pqf: &[u8]) -> Result<Self, InvalidJoin> {
        let (p, q, f) = split_pqf_bytes(pqf);

        let p = match self.scheme_type() {
            SchemeType::File => file_path_join_abs_bytes(self.path_str().as_bytes(), p),
            _                => p.into(),
        };

        self.join_bytes_new_abs_pqf_parts(p, q, f)
    }

    /// Join with an absolute PQF as parts.
    pub(super) fn join_bytes_new_abs_pqf_parts<'a, P: Into<FilePath<'a>> + Into<SpecialNotFilePath<'a>> + Into<NonSpecialPath<'a>>, Q: Into<MaybeSpecialQuery<'a>> + Into<MaybeNonSpecialQuery<'a>>, F: Into<MaybeFragment<'a>>>(&self, path: P, query: Q, fragment: F) -> Result<Self, InvalidJoin> {
        let path     = SegmentedPath::new(path    , self.scheme_type().into());
        let query    = MaybeQuery   ::new(query   , self.query_type ()       );
        let fragment = MaybeFragment::new(fragment                           );

        Ok(match self.has_host() {
            true => {
                let truncate = self.details.path_start as usize;

                let len = truncate + path.len() + query.search_len() + fragment.hash_len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let mut serialization = UrlString::with_capacity(len as u32);
                let mut details       = self.details;

                unsafe {
                    serialization.modify(|serialization| {
                        serialization.extend_unchecked([self.as_str().get_unchecked(..truncate), path.as_str()]);

                        if let Some(query) = query.as_str() {
                            details.query_mark = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["?", query]);
                        } else {
                            details.query_mark = None;
                        }

                        if let Some(fragment) = fragment.as_str() {
                            details.fragment_mark = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["#", fragment]);
                        } else {
                            details.fragment_mark = None;
                        }
                    });
                }

                unsafe {
                    Self::from_parts(serialization, details)
                }
            },

            false => {
                let truncate = self.details.scheme_mark as usize + 1;

                let fake_host = match path.as_str().starts_with("//") {
                    true  => Some("/."),
                    false => None      ,
                };

                let len = truncate + fake_host.map_or_default(str::len) + path.len() + query.search_len() + fragment.hash_len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let mut serialization = UrlString::with_capacity(len as u32);
                let mut details       = self.details;

                unsafe {
                    serialization.modify(|serialization| {
                        serialization.push_str_unchecked(self.as_str().get_unchecked(..truncate));

                        if let Some(fake_host) = fake_host {
                            serialization.push_str_unchecked(fake_host);
                        }

                        details.path_start = serialization.len() as u32;

                        serialization.push_str_unchecked(path.as_str());

                        if let Some(query) = query.as_str() {
                            details.query_mark = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["?", query]);
                        } else {
                            details.query_mark = None;
                        }

                        if let Some(fragment) = fragment.as_str() {
                            details.fragment_mark = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["#", fragment]);
                        } else {
                            details.fragment_mark = None;
                        }
                    });
                }

                unsafe {
                    Self::from_parts(serialization, details)
                }
            }
        })
    }
}
