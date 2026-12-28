//! Query.

use crate::prelude::*;

/// Query.
///
/// The columns are:
///
///  1. SpecialQuery::new.
///
///  2. NonSpecialQuery::new.
///
///  3. SpecialQuerySegment::new.
///
///  4. NonSpecialQuerySegment::new.
///
///  5. SpecialQueryName::new.
///
///  6. NonSpecialQueryName::new.
///
///  7. SpecialQueryValue::new.
///
///  8. NonSpecialQueryValue::new.
///
///  9. encode_query_part.
///
/// 10. decode_query_part.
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
            print!(  "{:.3}", self.bbt.bench(|| SpecialQuery          ::new(&*value)));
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
