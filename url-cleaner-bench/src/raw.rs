//! Benchmark without IO overhead.

use clap::Parser;

use crate::prelude::*;

/// Benchmark without IO overhead.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub basic_bench_thing: BasicBenchThing,
    /// The [`CacheTarget`].
    #[arg(long)]
    pub cache: CacheTarget,
}

impl Args {
    /// Do the command.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub fn r#do(self) {
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("???");

        let job = Job {
            context: Default::default(),
            cleaner: Cleaner::get_bundled().expect("???").1.borrowed(),
            secrets: &Default::default(),
            thread_hider: None,
            runtime_handle: runtime.handle().clone(),
            http_client: Some(&Default::default()),
            cache_client: &runtime.block_on(CacheClient::new(self.cache)),
            cache_config: Default::default()
        };

        for (i, line) in (1..).zip(std::io::stdin().lines().map(Result::unwrap)) {
            print!("{i}");

            print!("\t{:.2}", self.basic_bench_thing.bench(|| job.r#do(&*line)));

            println!();
        }
    }
}
