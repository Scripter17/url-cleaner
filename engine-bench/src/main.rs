//! URL Cleaner Engine Bench.

use clap::Parser;

/// [`print`] then flush STDOUT.
macro_rules! cell {
    ($($x:tt)*) => {
        print!($($x)*);
        std::io::stdout().flush().expect("???");
    }
}

pub mod task;
pub mod cleaner;
pub mod cache;

/// Prelude.
pub mod prelude {
    pub use std::path::PathBuf;
    pub use std::io::Write;

    pub use clap::Parser;

    pub use url_cleaner_engine::prelude::*;
    pub use utils::*;
}

#[expect(rustdoc::bare_urls, reason = "It'd look bad in the console.")]
/// URL Cleaner Engine Bench.
///
/// Licensed under the Affero GNU Public License version 3.0 or later.
///
/// https://www.gnu.org/licenses/agpl-3.0.html
///
/// https://github.com/Scripter17/url-cleaner
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    Task   (task   ::Args),
    Cleaner(cleaner::Args),
    Cache  (cache  ::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Task   (args) => args.r#do(),
            Self::Cleaner(args) => args.r#do(),
            Self::Cache  (args) => args.r#do(),
        }
    }
}

fn main() {
    Args::parse().r#do();
}
