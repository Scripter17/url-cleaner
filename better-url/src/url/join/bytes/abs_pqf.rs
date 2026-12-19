//! Joining with an absolute PQF.

use crate::prelude::*;

impl BetterUrl {
    /// Join with an absolute PQF.
    pub(super) fn join_bytes_abs_pqf(&mut self, pqf: &[u8]) -> Result<(), InvalidJoin> {
        let (p, q, f) = split_pqf_bytes(pqf);

        let p = match self.scheme_type() {
            SchemeType::File => file_path_join_abs_bytes(self.path_str().as_bytes(), p),
            _                => p.into(),
        };

        self.join_bytes_abs_pqf_parts(p, q, f)
    }

    /// Join with an absolute PQF as parts.
    pub(super) fn join_bytes_abs_pqf_parts<'a, P: Into<FilePath<'a>> + Into<SpecialNotFilePath<'a>> + Into<NonSpecialPath<'a>>, Q: Into<MaybeSpecialQuery<'a>> + Into<MaybeNonSpecialQuery<'a>>, F: Into<MaybeFragment<'a>>>(&mut self, path: P, query: Q, fragment: F) -> Result<(), InvalidJoin> {
        let path     = SegmentedPath::new(path    , self.scheme_type().into());
        let query    = MaybeQuery   ::new(query   , self.query_type ()       );
        let fragment = MaybeFragment::new(fragment                           );

        match self.has_host() {
            true => {
                let truncate = self.details.path_start as usize;

                let len = truncate + path.len() + query.search_len() + fragment.hash_len();

                if len > u32::MAX as usize {
                    Err(TooLong)?;
                }

                let mut qm = None;
                let mut fm = None;

                unsafe {
                    self.serialization.modify(|serialization| {
                        serialization.truncate(truncate);

                        serialization.reserve(len - truncate);

                        serialization.push_str_unchecked(path.as_str());

                        if let Some(query) = query.as_str() {
                            qm = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["?", query]);
                        }

                        if let Some(fragment) = fragment.as_str() {
                            fm = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["#", fragment]);
                        }
                    });
                }

                self.details.query_mark    = qm;
                self.details.fragment_mark = fm;

                debug_assert_eq!(len, self.len());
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

                let mut ps = 0;
                let mut qm = None;
                let mut fm = None;

                unsafe {
                    self.serialization.modify(|serialization| {
                        serialization.truncate(truncate);

                        serialization.reserve(len - truncate);

                        if let Some(fake_host) = fake_host {
                            serialization.push_str_unchecked(fake_host);
                        }

                        ps = serialization.len() as u32;

                        serialization.push_str_unchecked(path.as_str());

                        if let Some(query) = query.as_str() {
                            qm = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["?", query]);
                        }

                        if let Some(fragment) = fragment.as_str() {
                            fm = NonZero::new(serialization.len() as u32);

                            serialization.extend_unchecked(["#", fragment]);
                        }
                    });
                }

                self.details.path_start    = ps;
                self.details.query_mark    = qm;
                self.details.fragment_mark = fm;

                debug_assert_eq!(len, self.len());
            }
        }

        Ok(())
    }
}
