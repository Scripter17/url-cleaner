//! [`BytesExt`].

use crate::prelude::*;

/// An extension trait for [`[u8]`].
pub(crate) trait BytesExt {
    /** [`memchr()`].  */ fn memchr (&self, b: u8) -> Option<usize>;
    /** [`memrchr()`]. */ fn memrchr(&self, b: u8) -> Option<usize>;

    /// Get the address of the start.
    fn addr(&self) -> usize;

    /// [`Self::addr`] + [`str::len`].
    fn end_addr(&self) -> usize;
}

impl BytesExt for [u8] {
    #[inline] fn memchr (&self, b: u8) -> Option<usize> {memchr (self, b)}
    #[inline] fn memrchr(&self, b: u8) -> Option<usize> {memrchr(self, b)}

    fn addr(&self) -> usize {
        self.as_ptr().addr()
    }

    fn end_addr(&self) -> usize {
        self.addr() + self.len()
    }
}
