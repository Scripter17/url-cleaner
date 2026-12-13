//! Query.

use crate::prelude::*;

/// Query.
///
/// The columns are:
///
///  1. The line number starting at 1.
///
///  2. SpecialQuery::new.
///
///  3. NonSpecialQuery::new.
///
///  4. SpecialQuerySegment::new.
///
///  5. NonSpecialQuerySegment::new.
///
///  6. SpecialQueryName::new.
///
///  7. NonSpecialQueryName::new.
///
///  8. SpecialQueryValue::new.
///
///  9. NonSpecialQueryValue::new.
///
/// 10. encode_query_part.
///
/// 11. decode_query_part.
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

            print!("\t{:.3}", self.bbt.bench(|| SpecialQuery          ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| NonSpecialQuery       ::new(&*value)));

            print!("\t{:.3}", self.bbt.bench(|| SpecialQuerySegment   ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| NonSpecialQuerySegment::new(&*value)));

            print!("\t{:.3}", self.bbt.bench(|| SpecialQueryName      ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| NonSpecialQueryName   ::new(&*value)));

            print!("\t{:.3}", self.bbt.bench(|| SpecialQueryValue     ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| NonSpecialQueryValue  ::new(&*value)));

            print!("\t{:.3}", self.bbt.bench(|| better_url::util::encode_query_part((&*value).into())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::decode_query_part((&*value).into())));

            println!();
        }
    }
}
