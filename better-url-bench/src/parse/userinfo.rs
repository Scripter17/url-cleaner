//! Userinfo.

use crate::prelude::*;

/// Userinfo.
///
/// The columns are:
///
/// 1. Userinfo::new.
///
/// 2. Username::new.
///
/// 3. Password::new.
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
            print!(  "{:.3}", self.bbt.bench(|| Userinfo::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| Username::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| Password::new(&*value)));

            println!();
        }
    }
}
