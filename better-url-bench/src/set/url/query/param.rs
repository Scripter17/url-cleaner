//! Benchmark setting a query parameter.

use crate::prelude::*;

/// Benchmark setting a URL's query parameter.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all libraries.     */ #[arg(long)] pub all  : bool,
    /** Compare to Servo's URL crate. */ #[arg(long)] pub servo: bool,
    /** Compare to Ada's URL crate.   */ #[arg(long)] pub ada  : bool,

    /// The name to set.
    #[arg(long)]
    pub name: String,
    /// The index to set.
    #[arg(long)]
    pub index: isize,
    /// The value to set it to.
    #[arg(long)]
    pub value: Option<Option<String>>,

    /** The [`BasicBenchThing`]. */ #[command(flatten)] pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.servo |= self.all;
        self.ada   |= self.all;

        let name  = &self.name;
        let index = self.index;
        let value = self.value.as_ref().map(Option::as_deref);

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            match BetterUrl::new(&line) {
                Ok(url) => {
                    let r#type = url.query_type();
                    let value = value.map(|x| MaybeQueryValue::new(x, r#type));



                    print!("\t{:.3}", self.bbt.bench_with_input(|mut url| url.set_query_param(name, index, value.as_ref()), url));



                    if self.servo {
                        match url::Url::parse(&line) {
                            Ok(url) => {
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| {
                                    let mut query = unsafe {MaybeQuery::new_unchecked(url.query(), r#type)};

                                    if let Ok(true) = query.set(name, index, value.as_ref()) {
                                        url.set_query(query.into_owned().as_str());
                                    }
                                }, url));
                            },
                            Err(_) => print!("\t"),
                        }
                    }



                    if self.ada {
                        match ada_url::Url::parse(&*line, None) {
                            Ok(url) => {
                                print!("\t{:.3}", self.bbt.bench_with_input(|mut url| {
                                    let mut query = unsafe {MaybeQuery::new_unchecked(url.search().strip_prefix('?'), r#type)};

                                    if let Ok(true) = query.set(name, index, value.as_ref()) {
                                        url.set_search(query.into_owned().as_str());
                                    }
                                }, url));
                            },
                            Err(_) => print!("\t"),
                        }
                    }
                },
                Err(_) => {
                    if self.servo {print!("\t");}
                    if self.ada   {print!("\t");}
                },
            }



            println!();
        }
    }
}
