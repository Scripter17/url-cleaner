//! [`StringLocationError`].

use crate::prelude::*;

/// [`StringLocation::check`].
#[derive(Debug, Error)]
pub enum StringLocationError {
    /// Returned when an index is either not on a UTF-8 boundary or out of bounds.
    #[error("The requested index was either not on a UTF-8 boundary or out of bounds.")]
    InvalidIndex,
    /// Returned when a slice is either not on UTF-8 boundaries or out of bounds.
    #[error("The requested slice was either not on a UTF-8 boundaries or out of bounds.")]
    InvalidSlice,
}
