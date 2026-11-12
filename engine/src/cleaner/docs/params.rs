//! [`ParamsDocs`].

use crate::prelude::*;

/// Documentation for a [`Cleaner`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Suitability)]
#[serde(deny_unknown_fields)]
pub struct ParamsDocs {
    /// [`Params::flags`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub flags: VecMap<String, String>,
    /// [`Params::vars`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub vars: VecMap<String, VarDoc>,
    /// [`Params::sets`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub sets: VecMap<String, String>,
    /// [`Params::lists`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub lists: VecMap<String, String>,
    /// [`Params::maps`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub maps: VecMap<String, String>,
    /// [`Params::partitionings`].
    ///
    /// Defaulted.
    #[serde(default, skip_serializing_if = "is_default")]
    pub partitionings: VecMap<String, String>,
}
