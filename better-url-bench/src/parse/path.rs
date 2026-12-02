//! Path.

use crate::prelude::*;

/// Path.
///
/// The columns are:
///
///  1. The line number starting at 1.
///
///  2. FilePath::new.
///
///  3. SpecialNotFilePath::new.
///
///  4. NonSpecialPath::new.
///
///  5. OpaquePath::new.
///
///  6. The line number.
///
///  7. FilePathSegments::new.
///
///  8. SpecialNotFilePathSegments::new.
///
///  9. NonSpecialPathSegments::new.
///
/// 10. FilePathSegment::new.
///
/// 11. SpecialNotFilePathSegment::new.
///
/// 12. NonSpecialPathSegment::new.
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

            print!("\t{:.2}", self.bbt.bench(|| FilePath          ::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| SpecialNotFilePath::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| NonSpecialPath    ::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| OpaquePath        ::new(&*value)));

            print!("\t{:.2}", self.bbt.bench(|| FilePathSegments          ::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| SpecialNotFilePathSegments::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| NonSpecialPathSegments    ::new(&*value)));

            print!("\t{:.2}", self.bbt.bench(|| FilePathSegment          ::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| SpecialNotFilePathSegment::new(&*value)));
            print!("\t{:.2}", self.bbt.bench(|| NonSpecialPathSegment    ::new(&*value)));

            println!();
        }
    }
}
