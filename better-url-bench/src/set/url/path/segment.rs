//! Benchmark setting a path.

use crate::prelude::*;

/// Benchmark setting a URL's path segment.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all libraries.     */ #[arg(long)] pub all  : bool,
    /** Compare to Servo's URL crate. */ #[arg(long)] pub servo: bool,
    /** Compare to Ada's URL crate.   */ #[arg(long)] pub ada  : bool,

    /// The index to set.
    #[arg(long)]
    pub index: isize,
    /// The value to set it to.
    #[arg(long)]
    pub value: Option<String>,

    /** The [`BasicBenchThing`]. */ #[command(flatten)] pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        self.servo |= self.all;
        self.ada   |= self.all;

        for line in std::io::stdin().lock().lines().map(Result::unwrap) {
            match BetterUrl::new(&line) {
                Ok(url) if let Some(r#type) = url.segmented_path_type() => {
                    let value = self.value.as_deref().map(|x| PathSegment::new(x, r#type));



                    print!("{:.3}", self.bbt.bench_with_input(|mut url| url.set_path_segment(self.index, value.as_ref()), url));



                    if self.servo {
                        match url::Url::parse(&line) {
                            Ok(url) => {
                                let servo = self.bbt.bench_with_input(|mut url| {
                                    let mut path = unsafe {SegmentedPath::new_unchecked(url.path(), r#type)};

                                    if let Ok(true) = path.set(self.index, value.as_ref()) {
                                        url.set_path(path.into_owned().as_str());
                                    }
                                }, url);

                                print!("\t{servo:.3}");
                            },
                            Err(_) => print!("\t"),
                        }
                    }



                    if self.ada {
                        match ada_url::Url::parse(&line, None) {
                            Ok(url) => {
                                let ada = self.bbt.bench_with_input(|mut url| {
                                    let mut path = unsafe {SegmentedPath::new_unchecked(url.pathname(), r#type)};

                                    if let Ok(true) = path.set(self.index, value.as_ref()) {
                                        let _ = url.set_pathname(Some(path.into_owned().as_str()));
                                    }
                                }, url);

                                print!("\t{ada:.3}");
                            },
                            Err(_) => print!("\t"),
                        }
                    }
                },
                _ => {
                    if self.servo {print!("\t");}
                    if self.ada   {print!("\t");}
                },
            }

            println!();
        }
    }
}
