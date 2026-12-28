//! Port.

use crate::prelude::*;

/// Port.
///
/// The columns are:
///
/// 1. Port::new.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for value in std::io::stdin().lock().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench(|| Port::new(&*value)));

            println!();
        }
    }
}
