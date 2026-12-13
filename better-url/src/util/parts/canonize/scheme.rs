//! [`Scheme`].

use crate::prelude::*;

/// Canonize the input for the protocol setter to a form parsable by [`Scheme`].
pub fn canonize_scheme_setter<'a>(mut value: Cow<'a, str>) -> (bool, Cow<'a, str>) {
    let mut changed = false;

    if let Some(i) = value.memchr(b':') {
        unsafe {
            value.truncate_unchecked(i);
        }
        changed = true;
    }

    let (a, value) = canonize_part_setter(value);

    changed |= a;

    (changed, value)
}
