//! Host.

use crate::prelude::*;

/// Host.
///
/// The columns are:
///
///  1. The line number starting at 1.
///
///  2. FileHost::new.
///
///  3. SpecialNotFileHost::new.
///
///  4. NonSpecialHost::new.
///
///  5. DomainHost::new.
///
///  6. Ipv4Host::new.
///
///  7. Ipv6Host::new.
///
///  8. OpaqueHost::new.
///
///  9. EmptyHost::new.
///
/// 10. url::Host::parse.
///
/// 11. url::Host::parse_opaque.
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

            print!("\t{:.3}", self.bbt.bench(|| FileHost          ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| SpecialNotFileHost::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| NonSpecialHost    ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| DomainHost        ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| Ipv4Host          ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| Ipv6Host          ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| OpaqueHost        ::new(&*value)));
            print!("\t{:.3}", self.bbt.bench(|| EmptyHost         ::new(&*value)));

            print!("\t{:.3}", self.bbt.bench(|| url::Host::parse       (& value)));
            print!("\t{:.3}", self.bbt.bench(|| url::Host::parse_opaque(& value)));

            println!();
        }
    }
}
