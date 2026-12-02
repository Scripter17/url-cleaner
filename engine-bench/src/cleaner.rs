//! Cleaners.

use crate::prelude::*;

/// Cleaners.
#[derive(Debug, Parser)]
pub struct Args {
    /// The Cleaner.
    #[arg(long)]
    pub cleaner: Option<PathBuf>,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        println!("{:.2}", self.bbt.bench(|| Cleaner::load_or_new_bundled(self.cleaner.as_deref())));
    }
}
