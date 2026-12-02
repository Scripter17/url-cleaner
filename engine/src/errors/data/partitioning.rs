//! [`PartitioningSourceError`].

use crate::prelude::*;

/// [`PartitioningSource::get`].
#[derive(Debug, Error)]
pub enum PartitioningSourceError {
    /** [`StringSourceError`]. */ #[error(transparent)] StringSourceError(#[from] StringSourceError  ),
    /** [`StringNotFound`].    */ #[error(transparent)] StringNotFound   (#[from] StringNotFound     ),
    /** [`ConditionError`].    */ #[error(transparent)] ConditionError   (#[from] Box<ConditionError>),
}

impl From<ConditionError> for PartitioningSourceError {fn from(value: ConditionError) -> Self {Box::new(value).into()}}
