//! Benchmarking.

use crate::prelude::*;

pub mod suite;
pub mod cli;
pub mod site;
pub mod site_client;

mod tool;

/// Prelude module for importing everything here better.
pub mod prelude {
    pub use crate::prelude::*;

    pub use super::tool::*;

    /// The out directory.
    pub const OUT: &str = "urlc-tool/out/bench";
    /// The tmp directory.
    pub const TMP: &str = "urlc-tool/tmp/bench";
}

/// Benchmarking.
#[derive(Debug, Parser)]
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
pub enum Args {
    Suite     (suite      ::Args),
    Cli       (cli        ::Args),
    Site      (site       ::Args),
    SiteClient(site_client::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Suite     (args) => args.r#do(),
            Self::Cli       (args) => println!("{}", args.r#do()),
            Self::Site      (args) => println!("{}", args.r#do()),
            Self::SiteClient(args) => println!("{}", args.r#do()),
        }
    }
}
