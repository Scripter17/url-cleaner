//! Scheme.

use std::io::BufRead;

use clap::Parser;

use better_url::prelude::*;

use crate::util::BasicBenchThing;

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
    pub basic_bench_thing: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for (i, value) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            print!("\t{:.2}", self.basic_bench_thing.bench(|| Scheme              ::new        (&*value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| better_url::util    ::make_scheme(&*value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SchemeDetails       ::parse      (& value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SchemeDetails       ::parse_input(& value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SpecialSchemeDetails::parse      (& value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SpecialSchemeDetails::parse_input(& value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SchemeDetails       ::check      (& value)));
            print!("\t{:.2}", self.basic_bench_thing.bench(|| SchemeDetails       ::check_input(& value)));

            println!();
        }
    }
}
