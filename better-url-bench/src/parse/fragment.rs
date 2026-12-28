//! Fragment.

use crate::prelude::*;

/// Fragment.
///
/// The columns are:
///
/// 1. Fragment::new.
///
/// 2. FragmentQuery::new.
///
/// 3. FragmentQuerySegment::new.
///
/// 4. FragmentQueryName::new.
///
/// 5. FragmentQueryValue::new.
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
            print!(  "{:.3}", self.bbt.bench(|| Fragment            ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQuery       ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQuerySegment::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQueryName   ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQueryValue  ::new(&*value)));

            println!();
        }
    }
}
