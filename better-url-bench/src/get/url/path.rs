//! Path.

use crate::prelude::*;

/// Path.
///
/// Compares against BetterUrl::path_str.
#[derive(Debug, Parser)]
pub struct Args {
    /** --burl-typed, --servo, and --ada */ #[arg(long)] pub all       : bool,
    /** BetterUrl::path                  */ #[arg(long)] pub burl_typed: bool,
    /** url::Url::path                   */ #[arg(long)] pub servo     : bool,
    /** ada_url::Url::pathname           */ #[arg(long)] pub ada       : bool,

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
            print!("{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.path_str())} else {None}, &BetterUrl::new(&line)));

            if self.burl_typed {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.path())    } else {None}, &BetterUrl::   new  (&line      )));}
            if self.servo      {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.path())    } else {None}, &url::Url::    parse(&line      )));}
            if self.ada        {print!("\t{:.3}", self.bbt.bench_with_input(|url| if let Ok(url) = url {Some(url.pathname())} else {None}, &ada_url::Url::parse(&line, None)));}

            println!();
        }
    }
}
