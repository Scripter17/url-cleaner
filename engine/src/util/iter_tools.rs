//! [`Iterator`] tools.

use crate::prelude::*;

/// Allows [`Iterator::collect`]ing an [`Iterator`] of [`bool`]s like [`Iterator::all`].
///
/// Used to simulate a fallible [`Iterator::all`] by collecting `Result<bool, E>` into `Result<All, E>`.`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Suitability)]
pub struct All(pub bool);

impl FromIterator<bool> for All {
    fn from_iter<I: IntoIterator<Item = bool>>(iter: I) -> Self {
        Self(iter.into_iter().all(|x| x))
    }
}

/// Allows [`Iterator::collect`]ing an [`Iterator`] of [`bool`]s like [`Iterator::any`].
///
/// Used to simulate a fallible [`Iterator::any`] by collecting `Result<bool, E>` into `Result<All, E>`.`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Suitability)]
pub struct Any(pub bool);

impl FromIterator<bool> for Any {
    fn from_iter<I: IntoIterator<Item = bool>>(iter: I) -> Self {
        Self(iter.into_iter().any(|x| x))
    }
}
