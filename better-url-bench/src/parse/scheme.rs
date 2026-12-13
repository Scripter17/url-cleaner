//! Scheme.

use crate::prelude::*;

/// Scheme.
///
/// The columns are:
///
/// 1. The line number starting at 1.
///
/// 2. Scheme::new.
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

            print!("\t{:.3}", self.bbt.bench(|| Scheme              ::new        ( &*value        )));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util    ::make_scheme((&*value).into())));
            print!("\t{:.3}", self.bbt.bench(|| SchemeDetails       ::parse      ( & value        )));
            print!("\t{:.3}", self.bbt.bench(|| SchemeDetails       ::parse_input( & value        )));
            print!("\t{:.3}", self.bbt.bench(|| SpecialSchemeDetails::parse      ( & value        )));
            print!("\t{:.3}", self.bbt.bench(|| SpecialSchemeDetails::parse_input( & value        )));
            print!("\t{:.3}", self.bbt.bench(|| SchemeDetails       ::check      ( & value        )));
            print!("\t{:.3}", self.bbt.bench(|| SchemeDetails       ::check_input( & value        )));

            println!();
        }
    }
}
