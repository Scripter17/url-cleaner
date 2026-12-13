//! Benchmark URL parsing.

use crate::prelude::*;

/// Benchmark URL parsing and compare against other implementations.
///
/// The columns are:
///
///  1. The line number starting at 1.
///
///  2. BetterUrl::new.
///
///  3. (if --ref-burl) RefBetterUrl::new.
///
///  4. (if --ref-burl) The current row's column 3 divided by the current row's column 2.
///
///  5. (if --ref-burl) The current sum of column 3 divided by the current sum of column 2.
///
///  6. (if --servo) url::Url::parse.
///
///  7. (if --servo) The current row's column 6 divided by the current row's column 2.
///
///  8. (if --servo) The current sum of column 6 divided by the current sum of column 2.
///
///  9. (if --servo-plus) url::Url::parse + DomainHostDetails::parse_unchecked.
///
/// 10. (if --servo-plus) The current row's column 9 divided by the current row's column 2.
///
/// 11. (if --servo-plus) The current sum of column 9 divided by the current sum of column 2.
///
/// 12. (if --ada) ada_url::Url::parse.
///
/// 13. (if --ada) The current row's column 12 divided by the current row's column 2.
///
/// 14. (if --ada) The current sum of column 12 divided by the current sum of column 2.
///
/// 15. (if --ada-plus) ada_url::Url::parse + DomainHostDetails::parse_unchecked.
///
/// 16. (if --ada-plus) The current row's column 15 divided by the current row's column 2.
///
/// 17. (if --ada-plus) The current sum of column 15 divided by the current sum of column 2.
///
/// Because Better URL Bench enables Better URL's `psl` feature, comparisons 2 and 4 are going to be closer (but probably a bit above) the "actual" performance factor.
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
        let mut burl_total       = MyDuration::default();
        let mut ref_burl_total   = MyDuration::default();
        let mut servo_total      = MyDuration::default();
        let mut servo_plus_total = MyDuration::default();
        let mut ada_total        = MyDuration::default();
        let mut ada_plus_total   = MyDuration::default();

        self.ref_burl   |= self.all;
        self.servo      |= self.all;
        self.servo_plus |= self.all;
        self.ada        |= self.all;
        self.ada_plus   |= self.all;

        for (i, line) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            let burl = self.bbt.bench(|| BetterUrl::new(&*line));
            burl_total += burl;
            print!("\t{burl:.3}");



            if self.ref_burl {
                let ref_burl = self.bbt.bench(|| RefBetterUrl::new(&*line));

                ref_burl_total += ref_burl;

                let factor       = ref_burl       / burl      ;
                let total_factor = ref_burl_total / burl_total;

                print!("\t{ref_burl:.3}\t{factor:.3}\t{total_factor:.3}");
            }



            let servo = self.servo.then(|| {
                let servo = self.bbt.bench(|| url::Url::parse(&line));

                servo_total += servo;

                let factor       = servo       / burl      ;
                let total_factor = servo_total / burl_total;

                print!("\t{servo:.3}\t{factor:.3}\t{total_factor:.3}");

                servo
            });

            if self.servo_plus {
                let servo_result = url::Url::parse(&line).ok();

                let servo = servo.unwrap_or_else(|| self.bbt.bench(|| url::Url::parse(&line)));
                let servo_plus = servo + self.bbt.bench(|| servo_result.as_ref().and_then(|url| url.domain().map(DomainHostDetails::parse_unchecked)));

                servo_plus_total += servo_plus;

                let plus_factor       = servo_plus       / burl      ;
                let plus_total_factor = servo_plus_total / burl_total;

                print!("\t{servo_plus:.3}\t{plus_factor:.3}\t{plus_total_factor:.3}");
            }



            let ada = self.ada.then(|| {
                let ada = self.bbt.bench(|| ada_url::Url::parse(&line, None));

                ada_total += ada;

                let factor       = ada       / burl      ;
                let total_factor = ada_total / burl_total;

                print!("\t{ada:.3}\t{factor:.3}\t{total_factor:.3}");

                ada
            });

            if self.ada_plus {
                let ada_result = ada_url::Url::parse(&line, None);

                let ada = ada.unwrap_or_else(|| self.bbt.bench(|| ada_url::Url::parse(&line, None)));
                let ada_plus = ada + self.bbt.bench(|| {
                    if let Ok(url) = ada_result.as_ref()
                        && url.scheme_type() != ada_url::SchemeType::NotSpecial
                        && url.host_type  () == ada_url::HostType::Domain
                    {
                        Some(DomainHostDetails::parse_unchecked(url.hostname()))
                    } else {
                        None
                    }
                });

                ada_plus_total += ada_plus;

                let plus_factor       = ada_plus       / burl      ;
                let plus_total_factor = ada_plus_total / burl_total;

                print!("\t{ada_plus:.3}\t{plus_factor:.3}\t{plus_total_factor:.3}");
            }



            println!();
        }
    }
}
