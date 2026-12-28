//! Username.

use crate::prelude::*;

/// Username.
///
/// Compares against BetterUrl::username_str.
#[derive(Debug, Parser)]
pub struct Args {
    /** --burl-typed, --servo, and --ada */ #[arg(long)] pub all       : bool,
    /** BetterUrl::username              */ #[arg(long)] pub burl_typed: bool,
    /** url::Url::username               */ #[arg(long)] pub servo     : bool,
    /** ada_url::Url::username           */ #[arg(long)] pub ada       : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.burl_typed |= self.all;
        self.servo      |= self.all;
        self.ada        |= self.all;

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            print!("{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.username_str())} else {None}, &BetterUrl::new(&line)));

            if self.burl_typed {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.username())} else {None}, &BetterUrl::   new  (&line      )));}
            if self.servo      {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.username())} else {None}, &url::Url::    parse(&line      )));}
            if self.ada        {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.username())} else {None}, &ada_url::Url::parse(&line, None)));}

            println!();
        }
    }
}
