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
        let mut burl_total  = MyDuration::default();
        let mut icu4x_total = MyDuration::default();

        let icu_normalizer = icu_normalizer::uts46::Uts46MapperBorrowed::new();

        if self.all {
            self.icu4x = true;
        }

        for (i, line) in (1..).zip(std::io::stdin().lines().map(Result::unwrap)) {
            print!("{i}");

            let burl = self.bbt.bench(|| better_url::util::uts46_map_normalize((*line).into()));
            burl_total += burl;

            print!("\t{burl:.3}");


            if self.icu4x {
                let icu4x = self.bbt.bench(|| icu_normalizer.map_normalize(line.chars()).collect::<String>());
                icu4x_total += icu4x;

                let factor       = icu4x       / burl      ;
                let factor_total = icu4x_total / burl_total;

                print!("\t{icu4x:.3}\t{factor:.3}\t{factor_total:.3}");
            }



            println!();
        }
    }
}
