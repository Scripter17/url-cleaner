//! Query parameters.

use std::num::NonZero;

use crate::prelude::*;

/// Query parameters.
#[derive(Debug, Parser)]
pub struct Args {
    /// The data.
    #[arg(long)]
    pub data: PathBuf,
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

/// The data.
#[derive(Debug, Deserialize)]
pub struct Data {
    /** The set of names and values.      */ pub parts        : Vec<String>,
    /** The set of names to search for.   */ pub searches     : Vec<String>,
    /** The number of segments per query. */ pub segment_count: NonZero<u8>,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let data = serde_json::from_str::<Data>(&std::fs::read_to_string(self.data).unwrap()).unwrap();

        let mut segments = Vec::new();

        for name in &data.parts {
            segments.push(name.clone());

            for value in &data.parts {
                segments.push(format!("{name}={value}"));
            }
        }

        let mut queries = Vec::new();

        for segment in &segments {
            fn gen_queries(prefix: String, segments: &[String], remaining: u8, out: &mut Vec<SpecialQuery<'static>>) {
                match remaining {
                    0 => out.push(prefix.into()),
                    x => for segment in segments {
                        gen_queries(format!("{prefix}&{segment}"), segments, x - 1, out);
                    }
                }
            }

            gen_queries(segment.clone(), &segments, data.segment_count.get() - 1, &mut queries);
        }

        for query in queries {
            let mut first = true;

            for search in &data.searches {
                for index in 0..data.segment_count.get() as isize {
                    if first {
                        print!("{:.3}", self.bbt.bench(|| query.find(search, index)));
                        first = false;
                    } else {
                        print!("\t{:.3}", self.bbt.bench(|| query.find(search, index)));
                    }
                }
            }

            println!();
        }
    }
}
