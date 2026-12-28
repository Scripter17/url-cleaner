//! Benchmark URL parsing.

use crate::prelude::*;

/// Benchmark URL parsing and compare against other implementations.
///
/// The columns are:
///
/// 1. BetterUrl::new.
///
/// 2. (if --ref-burl) RefBetterUrl::new.
///
/// 3. (if --servo) url::Url::parse.
///
/// 4. (if --servo-plus) url::Url::parse + DomainHostDetails::parse_unchecked.
///
/// 5. (if --ada) ada_url::Url::parse.
///
/// 6. (if --ada-plus) ada_url::Url::parse + DomainHostDetails::parse_unchecked.
#[derive(Debug, Parser)]
pub struct Args {
    /** --ref-burl, --servo, --servo-plus, --ada, and --ada-plus. */ #[arg(long)] pub all       : bool,
    /** Better URL's RefBetterUrl.                                */ #[arg(long)] pub ref_burl  : bool,
    /** Servo's url::Url::parse.                                  */ #[arg(long)] pub servo     : bool,
    /** Servo's url::Url::parse plus Better URL stuff.            */ #[arg(long)] pub servo_plus: bool,
    /** Ada's ada_url::Url::parse.                                */ #[arg(long)] pub ada       : bool,
    /** Ada's ada_url::Url::parse plus Better URL stuff.          */ #[arg(long)] pub ada_plus  : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.ref_burl   |= self.all;
        self.servo      |= self.all;
        self.servo_plus |= self.all;
        self.ada        |= self.all;
        self.ada_plus   |= self.all;

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench(|| BetterUrl::new(&*line)));

            if self.ref_burl {
                print!("\t{:.3}", self.bbt.bench(|| RefBetterUrl::new(&*line)));
            }

            let servo = self.servo.then(|| {
                let servo = self.bbt.bench(|| url::Url::parse(&line));
                print!("\t{servo:.3}");
                servo
            });

            if self.servo_plus {
                let servo_result = url::Url::parse(&line).ok();
                let servo = servo.unwrap_or_else(|| self.bbt.bench(|| url::Url::parse(&line)));

                print!("\t{:.3}", servo + self.bbt.bench(|| servo_result.as_ref().and_then(|url| url.domain().map(DomainHostDetails::parse_unchecked))));
            }

            let ada = self.ada.then(|| {
                let ada = self.bbt.bench(|| ada_url::Url::parse(&line, None));
                print!("\t{ada:.3}");
                ada
            });

            if self.ada_plus {
                let ada_result = ada_url::Url::parse(&line, None);
                let ada = ada.unwrap_or_else(|| self.bbt.bench(|| ada_url::Url::parse(&line, None)));

                print!("\t{:.3}", ada + self.bbt.bench(|| {
                    if let Ok(url) = ada_result.as_ref()
                        && url.scheme_type() != ada_url::SchemeType::NotSpecial
                        && url.host_type  () == ada_url::HostType::Domain
                    {
                        Some(DomainHostDetails::parse_unchecked(url.hostname()))
                    } else {
                        None
                    }
                }));
            }



            println!();
        }
    }
}
