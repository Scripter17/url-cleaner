//! UTS-46 mapping and normalizing.

use crate::prelude::*;

/// UTS-46 mapping and normalizing.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all alternatives. */ #[arg(long)] pub all  : bool,
    /** Compare to ICU4X.            */ #[arg(long)] pub icu4x: bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        let icu_normalizer = icu_normalizer::uts46::Uts46MapperBorrowed::new();

        self.icu4x |= self.all;

        for line in std::io::stdin().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench(|| better_url::util::uts46_map_normalize((*line).into())));

            if self.icu4x {
                print!("\t{:.3}", self.bbt.bench(|| icu_normalizer.map_normalize(line.chars()).collect::<String>()));
            }

            println!();
        }
    }
}
