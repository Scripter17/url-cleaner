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
        self.burl_typed  |= self.all;
        self.servo       |= self.all;
        self.servo_typed |= self.all;
        self.ada         |= self.all;

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host_str()} else {None}, &BetterUrl::new(&line)));

            if self.burl_typed  {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host()          } else {None}, &BetterUrl::new     (&line)));}
            if self.servo       {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host_str()      } else {None}, &url::Url::parse    (&line)));}
            if self.servo_typed {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {url.host()          } else {None}, &url::Url::parse    (&line)));}
            if self.ada         {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.hostname())} else {None}, &ada_url::Url::parse(&line, None)));}

            println!();
        }
    }
}
