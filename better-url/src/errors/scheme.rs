//! Scheme stuff.

use thiserror::Error;

use crate::prelude::*;

/** Invalid scheme.                  */ #[derive(Debug, Error)] #[error("Invalid scheme."                 )] pub struct InvalidScheme              ;
/** Invalid special scheme.          */ #[derive(Debug, Error)] #[error("Invalid special scheme."         )] pub struct InvalidSpecialScheme       ;
/** Invalid file scheme.             */ #[derive(Debug, Error)] #[error("Invalid file scheme."            )] pub struct InvalidFileScheme          ;
/** Invalid special not file scheme. */ #[derive(Debug, Error)] #[error("Invalid special not file scheme.")] pub struct InvalidSpecialNotFileScheme;
/** Invalid non special scheme.      */ #[derive(Debug, Error)] #[error("Invalid non special scheme."     )] pub struct InvalidNonSpecialScheme    ;

/// The errors that can happen when setting a scheme.
#[derive(Debug, Error)]
pub enum SetSchemeError {
    /** [`InvalidScheme`]. */ #[error(transparent)] InvalidScheme(#[from] InvalidScheme),
    /** [`TooLong`].       */ #[error(transparent)] TooLong      (#[from] TooLong      ),
}
