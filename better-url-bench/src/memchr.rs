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

        let mut burl_total = MyDuration::default();
        let mut libc_total = MyDuration::default();
        let mut rust_total = MyDuration::default();
        let mut ipos_total = MyDuration::default();
        let mut iany_total = MyDuration::default();
        let mut scon_total = MyDuration::default();

        for (i, x) in (1..).zip(std::io::stdin().lines().map(Result::unwrap)) {
            print!("{i}");



            let burl = self.bbt.bench(|| better_url::util::memchr(x.as_bytes(), byte));
            burl_total += burl;
            print!("\t{burl:.3}");



            let libc = self.bbt.bench(|| unsafe {libc::memchr(x.as_ptr() as _, byte as _, x.len())});
            libc_total += libc;

            let factor       = libc       / burl      ;
            let factor_total = libc_total / burl_total;

            print!("\t{libc:.3}\t{factor:.3}\t{factor_total:.3}");



            let rust = self.bbt.bench(|| memchr::memchr(byte, x.as_bytes()));
            rust_total += rust;

            let factor       = rust       / burl      ;
            let factor_total = rust_total / burl_total;

            print!("\t{rust:.3}\t{factor:.3}\t{factor_total:.3}");



            let ipos = self.bbt.bench(|| x.bytes().position(|b| b == byte));
            ipos_total += ipos;

            let factor       = ipos       / burl      ;
            let factor_total = ipos_total / burl_total;

            print!("\t{ipos:.3}\t{factor:.3}\t{factor_total:.3}");



            let iany = self.bbt.bench(|| x.bytes().any(|b| b == byte));
            iany_total += iany;

            let factor       = iany       / burl      ;
            let factor_total = iany_total / burl_total;

            print!("\t{iany:.3}\t{factor:.3}\t{factor_total:.3}");



            let scon = self.bbt.bench(|| x.as_bytes().contains(&byte));
            scon_total += scon;

            let factor       = scon       / burl      ;
            let factor_total = scon_total / burl_total;

            print!("\t{scon:.3}\t{factor:.3}\t{factor_total:.3}");



            println!();
        }
    }
}
