//! URL Cleaner Site CLIent.
//!
//! Licensed under the Affero GNU Public License version 3.0 or later.
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>

#![expect(clippy::unwrap_used       , reason = "It's fiiiiine.")]
#![expect(clippy::missing_panics_doc, reason = "It's fiiiiine.")]

/// Prelude module for importing everything here better.
pub mod prelude {
    pub use clap::{Parser, ValueEnum};
}

use prelude::*;

pub mod get;
pub mod clean;

/// The lines of help text.
const HELP_LINES: &[&str] = &[
    const_str::format!("URL Cleaner Site CLIent - v{}", env!("CARGO_PKG_VERSION")),
    "A CLI client to URL Cleaner Site",
    "Licensed under the Affero General Public License V3 or later",
    "https://www.gnu.org/licenses/agpl-3.0.html",
    env!("CARGO_PKG_REPOSITORY"),
];

/// The args.
#[derive(Debug, Parser)]
#[command(about = HELP_LINES[0], long_about = const_str::join!(HELP_LINES, "\n\n"))]
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
pub enum Args {
    Get  (get  ::Args),
    Clean(clean::Args)
}

impl Args {
    /// Do the command.
    pub async fn r#do(self) {
        match self {
            Self::Get  (args) => args.r#do().await,
            Self::Clean(args) => args.r#do().await
        }
    }
}

#[tokio::main]
async fn main() {
    Args::parse().r#do().await;
}
