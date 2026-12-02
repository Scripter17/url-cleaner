//! Cleaners.

use crate::prelude::*;

/// Cleaners.
#[derive(Debug, Parser)]
pub struct Args {
    /// The CacheTarget.
    #[arg(long)]
    pub cache: CacheTarget,
    /// The nums.
    #[arg(long, num_args = 1.., default_values_t = [0, 1, 10, 100, 1_000, 10_000, 100_000, 1_000_000])]
    pub nums: Vec<u64>,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    #[expect(clippy::missing_panics_doc, reason = "It's fine.")]
    pub fn r#do(self) {
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("???");

        let cache = runtime.block_on(CacheClient::new(self.cache));

        for num in self.nums {
            cell!("{num}");



            runtime.block_on(async {
                for i in 0..num {
                    cache.write(&i.to_string(), &i.to_string(), Some(&i.to_string()), std::time::Duration::from_secs(1), Default::default()).await.expect("???");
                }
            });



            cell!("\t{:.2}", self.bbt.bench(|| {
                runtime.block_on(cache.write("abc", "def", Some("ghi"), std::time::Duration::from_secs(1), Default::default())).expect("???");
            }));



            cell!("\t{:.2}", self.bbt.bench(|| {
                runtime.block_on(cache.read("abc", "def", Default::default())).expect("???");
            }));



            println!();
        }
    }
}
