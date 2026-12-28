//! [`BidiDetail::parse`].

use crate::prelude::*;

/// BidiDetail::parse.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for line in std::io::stdin().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench(|| BidiDetail::parse(&line)));

            println!();
        }
    }
}

