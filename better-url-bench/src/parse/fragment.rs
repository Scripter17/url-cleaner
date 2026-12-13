//! Fragment.

use crate::prelude::*;

/// Fragment.
///
/// The columns are:
///
/// 1. The line number starting at 1.
///
/// 2. Fragment::new.
///
/// 3. FragmentQuery::new.
///
/// 4. FragmentQuerySegment::new.
///
/// 5. FragmentQueryName::new.
///
/// 6. FragmentQueryValue::new.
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

            print!("\t{:.3}", self.bbt.bench(|| Fragment            ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQuery       ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQuerySegment::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQueryName   ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| FragmentQueryValue  ::new(&*value)));

            println!();
        }
    }
}
