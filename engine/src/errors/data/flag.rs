//! [`FlagSourceError`].

use crate::prelude::*;

/// [`FlagSource::get`].
#[derive(Debug, Error)]
pub enum FlagSourceError {
    /** [`StringSourceError`]. */ #[error(transparent)] StringSourceError(#[from] Box<StringSourceError>),
    /** [`StringNotFound`].    */ #[error(transparent)] StringNotFound   (#[from] StringNotFound        ),
    /** [`NotInFunction`].     */ #[error(transparent)] NotInFunction    (#[from] NotInFunction         ),
}

impl From<StringSourceError> for FlagSourceError {fn from(value: StringSourceError) -> Self {Box::new(value).into()}}
