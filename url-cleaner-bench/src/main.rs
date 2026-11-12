//! URL Cleaner Bench.

use clap::Parser;

pub mod raw;

pub mod util;

/// Prelude.
pub mod prelude {
    pub use url_cleaner_engine::prelude::*;
    pub use crate::util::*;
}

/// URL Cleaner Bench.
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    Raw(raw::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Raw(args) => args.r#do(),
        }
    }
}

fn main() {
    Args::parse().r#do();
}
