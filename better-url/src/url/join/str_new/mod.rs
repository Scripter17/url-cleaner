//! [`BetterUrl::join`].

use crate::prelude::*;

mod scheme;
mod no_scheme;

mod abs_pqf;
mod rel_pqf;

impl BetterUrl {
    /// Join in-place.
    /// # Errors
    /// If `value` isn't a valid join, returns the error [`InvalidJoin`].
    pub fn join_new<'a, T: Into<Cow<'a, str>>>(&self, value: T) -> Result<Self, InvalidJoin> {
        let mut value = value.into();

        canonize_parser_input(&mut value);

        if matches!(value.as_bytes(), [b'a'..=b'z' | b'A'..=b'Z', ..]) && let Some(i) = value.memchr(b':') && let Ok(scheme) = Scheme::new(unsafe {value.get_unchecked(..i)}) {
            self.join_new_scheme(scheme, unsafe {value.get_unchecked(i+1..)})
        } else {
            self.join_new_no_scheme(&value)
        }
    }
}
