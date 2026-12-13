//! Port.

use crate::prelude::*;

/// Port.
///
/// The columns are:
///
/// 1. The line number starting at 1.
///
/// 2. Port::new.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for (i, value) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            print!("\t{:.3}", self.bbt.bench(|| Port::new(&*value)));

            println!();
        }
    }
}
