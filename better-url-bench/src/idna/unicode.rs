//! ToUnicode.

use crate::prelude::*;

/// ToUnicode.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all parsers.       */ #[arg(long)] pub all  : bool,
    /** Compare to Servo's URL crate. */ #[arg(long)] pub servo: bool,
    /** Compare to Ada's URL crate.   */ #[arg(long)] pub ada  : bool,

    /** The [`BasicBenchThing`]. */ #[command(flatten)] pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.servo |= self.all;
        self.ada   |= self.all;

        for line in std::io::stdin().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench_with_input(better_url::util::domain_host_to_unicode, (*line).into()));

            if self.servo {
                print!("\t{:.3}", self.bbt.bench_with_input(idna::domain_to_unicode, &line));
            }

            if self.ada {
                print!("\t{:.3}", self.bbt.bench_with_input(ada_url::Idna::unicode, &line));
            }

            println!();
        }
    }
}
