//! PSL.

use psl::Psl;

use crate::prelude::*;

/// PSL.
///
/// The columns are:
///
/// 1. better_url::util::get_domain_suffix.
///
/// 2. psl::suffix.
///
/// 3. publicsuffix::List::suffix.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

/// The current Public Suffix List data.
///
/// Should be kept up to date with the ./update.sh at the crate root.
const PSL_DATA: &str = include_str!("public_suffix_list.dat");

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let dyn_list = publicsuffix::List::from_bytes(PSL_DATA.as_bytes()).unwrap();

        for line in std::io::stdin().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench(|| better_url::util::get_domain_suffix(&line)));

            print!("\t{:.3}", self.bbt.bench(|| psl::suffix(line.as_bytes())));

            print!("\t{:.3}", self.bbt.bench(|| dyn_list.suffix(line.as_bytes())));

            println!();
        }
    }
}
