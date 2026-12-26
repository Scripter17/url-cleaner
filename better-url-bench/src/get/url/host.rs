//! Host.

use crate::prelude::*;

/// Host.
///
/// Compares against BetterUrl::host_str.
#[derive(Debug, Parser)]
pub struct Args {
    /** --burl-typed, --servo, and --ada */ #[arg(long)] pub all        : bool,
    /** BetterUrl::host                  */ #[arg(long)] pub burl_typed : bool,
    /** url::Url::host_str               */ #[arg(long)] pub servo      : bool,
    /** url::Url::host                   */ #[arg(long)] pub servo_typed: bool,
    /** ada_url::Url::host               */ #[arg(long)] pub ada        : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        let mut burl_total        = MyDuration::default();
        let mut burl_typed_total  = MyDuration::default();
        let mut servo_total       = MyDuration::default();
        let mut servo_typed_total = MyDuration::default();
        let mut ada_total         = MyDuration::default();

        self.burl_typed  |= self.all;
        self.servo       |= self.all;
        self.servo_typed |= self.all;
        self.ada         |= self.all;

        for (i, line) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            let burl = self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host_str()} else {None}, &BetterUrl::new(&line));
            burl_total += burl;
            print!("\t{burl:.3}");



            if self.burl_typed {
                let burl_typed = self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host()} else {None}, &BetterUrl::new(&line));
                burl_typed_total += burl_typed;
                let factor       = burl_typed       / burl      ;
                let total_factor = burl_typed_total / burl_total;

                print!("\t{burl_typed:.3}\t{factor:.3}\t{total_factor:.3}");
            }



            if self.servo {
                let servo = self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host_str()} else {None}, &url::Url::parse(&line));
                servo_total += servo;
                let factor       = servo       / burl      ;
                let total_factor = servo_total / burl_total;

                print!("\t{servo:.3}\t{factor:.3}\t{total_factor:.3}");
            }



            if self.servo_typed {
                let servo_typed = self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host()} else {None}, &url::Url::parse(&line));
                servo_typed_total += servo_typed;
                let factor       = servo_typed       / burl      ;
                let total_factor = servo_typed_total / burl_total;

                print!("\t{servo_typed:.3}\t{factor:.3}\t{total_factor:.3}");
            }



            if self.ada {
                let ada = self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.hostname())} else {None}, &ada_url::Url::parse(&line, None));
                ada_total += ada;
                let factor       = ada       / burl      ;
                let total_factor = ada_total / burl_total;

                print!("\t{ada:.3}\t{factor:.3}\t{total_factor:.3}");
            }



            println!();
        }
    }
}
