//! [`BetterUrl::join`].

use crate::prelude::*;

mod scheme_start;

mod authority;
mod abs_path;
mod rel_path;

impl BetterUrl {
    /// Join in-place.
    /// # Errors
    /// If `value` isn't a valid join, returns the error [`InvalidJoin`].
    pub fn join<'a, T: Into<Cow<'a, str>>>(&mut self, value: T) -> Result<(), InvalidJoin> {
        let mut value = value.into();

        canonize_parser_input(&mut value);

        self.join_scheme_start(&value)
    }

    /// Replace the path.
    fn join_path_thing<'a, T: Into<SegmentedPath<'a>>>(&mut self, value: T) {
        let pa = self.path_start();

        unsafe {
            self.serialization.modify(|x| x.truncate(pa));
        }
        self.details.query_mark    = None;
        self.details.fragment_mark = None;

        let path = value.into();

        if !self.has_host() {
            match (path.as_str().starts_with("//"), self.details.path_start == self.details.scheme_mark + 1) {
                (true, true) => {
                    unsafe {
                        self.serialization.modify(|x| x.push_str("/."));
                    }
                    self.details.path_start = self.len() as u32;
                },
                (false, false) => {
                    unsafe {
                        self.serialization.modify(|x| x.truncate(x.len() - 2));
                    }
                    self.details.path_start = self.len() as u32;
                },
                _ => {}
            }
        }

        unsafe {
            self.serialization.modify(|x| x.push_str(path.as_str()));
        }
    }

    /// Push the query.
    fn join_push_query<'a, T: Into<MaybeQuery<'a>>>(&mut self, value: T) {
        if let Some(q) = value.into().as_str() {
            self.details.query_mark = NonZero::new(self.len() as u32);
            unsafe {
                self.serialization.modify(|x| x.extend(["?", q]));
            }
        }
    }

    /// Push the fragment.
    fn join_push_fragment<'a, T: Into<MaybeFragment<'a>>>(&mut self, value: T) {
        if let Some(f) = value.into().as_str() {
            self.details.fragment_mark = NonZero::new(self.len() as u32);
            unsafe {
                self.serialization.modify(|x| x.extend(["#", f]));
            }
        }
    }
}
