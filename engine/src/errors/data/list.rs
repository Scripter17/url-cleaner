//! [`ListSourceError`].

use crate::prelude::*;

/// [`ListSource::get`].
#[derive(Debug, Error)]
pub enum ListSourceError {
    /** [`StringSourceError`]. */ #[error(transparent)] StringSourceError(#[from] StringSourceError  ),
    /** [`StringNotFound`].    */ #[error(transparent)] StringNotFound   (#[from] StringNotFound     ),
    /** [`ConditionError`].    */ #[error(transparent)] ConditionError   (#[from] Box<ConditionError>),
    /** [`NotInFunction`].     */ #[error(transparent)] NotInFunction    (#[from] NotInFunction      ),
}

impl From<ConditionError> for ListSourceError {fn from(value: ConditionError) -> Self {Box::new(value).into()}}
