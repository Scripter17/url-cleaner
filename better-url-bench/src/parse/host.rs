//! Host.

use crate::prelude::*;

/// Host.
///
/// The columns are:
///
///  1. FileHost::new.
///
///  2. SpecialNotFileHost::new.
///
///  3. NonSpecialHost::new.
///
///  4. DomainHost::new.
///
///  5. Ipv4Host::new.
///
///  6. Ipv6Host::new.
///
///  7. OpaqueHost::new.
///
///  8. EmptyHost::new.
///
///  9. url::Host::parse.
///
/// 10. url::Host::parse_opaque.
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
            print!(  "{:.3}", self.bbt.bench(|| FileHost          ::new(&*value)));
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
