//! [`ParamsDiff`] stuff.

use crate::prelude::*;

/// The location of the ParamsDiff.
pub const PARAMS_DIFF: &str = "urlc-tool/tmp/bench/params_diff.json";

/// Deletes [`PARAMS_DIFF`] on [`std::ops::Drop`].
#[must_use = "Has a drop impl that deletes the params diff."]
#[derive(Debug)]
pub struct ParamsDiffDeleter;

impl std::ops::Drop for ParamsDiffDeleter {
    fn drop(&mut self) {
        match std::fs::remove_file(PARAMS_DIFF) {
            Ok(()) => {},
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
            Err(e) => panic!("{e:?}"),
        }
    }
}

/// Write the ParamsDiff.
pub fn write_params_diff(params_diff: Option<&str>) -> ParamsDiffDeleter {
    match params_diff {
        Some(params_diff) => new_file(PARAMS_DIFF).write_all(params_diff.as_bytes()).unwrap(),
        _ => match std::fs::remove_file(PARAMS_DIFF) {
            Ok(()) => {},
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
            Err(e) => panic!("{e:?}"),
        },
    }

    ParamsDiffDeleter
}
