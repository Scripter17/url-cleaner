//! Benchmarking tool for Better URL.
//!
//! Licensed under the Affero GNU Public License version 3.0 or later.
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>

#![allow(clippy::unwrap_used       , reason = "Shouldn't happen and if it does it's fine.")]
#![allow(clippy::missing_panics_doc, reason = "Shouldn't happen and if it does it's fine.")]

use clap::Parser;

pub mod parse;
pub mod set;
pub mod get;
pub mod idna;
#[cfg(feature = "psl")]
pub mod psl;
pub mod monitor;
pub mod check;
pub mod memchr;
pub mod sets;

/// Prelude module containing re-exports of stuff needed everywhere.
mod prelude {
    pub use std::io::BufRead;
    pub use std::path::PathBuf;

    pub use clap::Parser;
    pub use serde::Deserialize;

    pub use better_url::prelude::*;
    pub use utils::*;
}

#[expect(rustdoc::bare_urls, reason = "It'd look bad in the console.")]
/// Benchmarking tool for Better URL.
///
/// Licensed under the Affero GNU Public License version 3.0 or later.
///
/// https://www.gnu.org/licenses/agpl-3.0.html
///
/// https://github.com/Scripter17/url-cleaner
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    #[command(subcommand)] Parse(parse::Args),
    #[command(subcommand)] Set  (set  ::Args),
    #[command(subcommand)] Get  (get  ::Args),
    #[command(subcommand)] Idna (idna ::Args),
    #[cfg(feature = "psl")]
    Psl    (psl    ::Args),
    Monitor(monitor::Args),
    Check  (check  ::Args),
    Memchr (memchr ::Args),
    Sets   (sets   ::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Parse  (args) => args.r#do(),
            Self::Set    (args) => args.r#do(),
            Self::Get    (args) => args.r#do(),
            Self::Idna   (args) => args.r#do(),
            #[cfg(feature = "psl")]
            Self::Psl    (args) => args.r#do(),
            Self::Monitor(args) => args.r#do(),
            Self::Check  (args) => args.r#do(),
            Self::Memchr (args) => args.r#do(),
            Self::Sets   (args) => args.r#do(),
        }
    }
}

fn main() {
    Args::parse().r#do();
}
