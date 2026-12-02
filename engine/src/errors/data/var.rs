//! [`VarSourceError`].

use crate::prelude::*;

/// [`VarSource::get`].
#[derive(Debug, Error)]
pub enum VarSourceError {
    /** [`StringSourceError`]. */ #[error(transparent)] StringSourceError(#[from] Box<StringSourceError>),
    /** [`StringNotFound`].    */ #[error(transparent)] StringNotFound   (#[from] StringNotFound        ),
    /** [`NotInFunction`].     */ #[error(transparent)] NotInFunction    (#[from] NotInFunction         ),
}

impl From<StringSourceError> for VarSourceError {fn from(value: StringSourceError) -> Self {Box::new(value).into()}}
