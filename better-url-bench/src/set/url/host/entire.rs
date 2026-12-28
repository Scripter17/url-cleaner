//! Entire.

use crate::prelude::*;

/// Benchmark setting a URL's host.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all libraries.     */ #[arg(long)] pub all  : bool,
    /** Compare to Servo's URL crate. */ #[arg(long)] pub servo: bool,
    /** Compare to Ada's URL crate.   */ #[arg(long)] pub ada  : bool,

    /// The value to set it to.
    #[arg(long)]
    pub value: String,

    /** The [`BasicBenchThing`]. */ #[command(flatten)] pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.servo |= self.all;
        self.ada   |= self.all;

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            match BetterUrl::new(&line) {
                Ok(url) if let Ok(value) = Host::new(&self.value, url.scheme_type()) => {
                    print!("{:.3}", self.bbt.bench_with_input(|mut url| url.set_host(value.borrowed()), url.clone()));

                    print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_host(&self.value), url));

                    if self.servo {
                        match url::Url::parse(&line) {
                            Ok(url) => {
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_host(Some(value.as_str())), url.clone()));
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_host(Some(&self.value   )), url        ));
                            },
                            Err(_) => print!("\t\t"),
                        }
                    }



                    if self.ada {
                        match ada_url::Url::parse(&line, None) {
                            Ok(url) => {
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_hostname(Some(value.as_str())), url.clone()));
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_hostname(Some(&self.value   )), url        ));
                            },
                            Err(_) => print!("\t\t"),
                        }
                    }
                },
                _ => {
                    print!("\t");
                    if self.servo {print!("\t\t");}
                    if self.ada   {print!("\t\t");}
                },
            }

            println!();
        }
    }
}
