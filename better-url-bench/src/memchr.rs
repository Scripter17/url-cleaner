//! Memchr.

use crate::prelude::*;

/// Memchr.
#[derive(Debug, Parser)]
pub struct Args {
    /// The bytes to search for.
    #[arg(long)]
    pub byte: char,
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let byte = u8::try_from(self.byte).unwrap();

        for line in std::io::stdin().lines().map(Result::unwrap) {

            print!(  "{:.3}", self.bbt.bench(|| better_url::util::memchr(line.as_bytes(), byte)));
            print!("\t{:.3}", self.bbt.bench(|| unsafe {libc::memchr(line.as_ptr() as _, byte as _, line.len())}));
            print!("\t{:.3}", self.bbt.bench(|| memchr::memchr(byte, line.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| line.bytes().position(|b| b == byte)));
            print!("\t{:.3}", self.bbt.bench(|| line.bytes().any     (|b| b == byte)));
            print!("\t{:.3}", self.bbt.bench(|| line.as_bytes().contains(&byte)));

            println!();
        }
    }
}
