//! Extract.

use crate::prelude::*;

pub mod hosts;

/// Extract.
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    Hosts(hosts::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Hosts(args) => args.r#do(),
        }
    }
}


