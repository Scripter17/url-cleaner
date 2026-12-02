//! Tasks.

use crate::prelude::*;

/// Tasks.
///
/// The columns are:
///
/// 1. The line number starting at 1.
///
/// 2. Task::try_from with a &str.
///
/// 3. Task::try_from with a &[u8].
///
/// 4. Job::r#do with a &str.
///
/// 5. Job::r#do with a &[u8].
#[derive(Debug, Parser)]
pub struct Args {
    /** The Cleaner.                    */ #[arg(long                            )] pub cleaner       : Option<PathBuf>,
    /** The JobContext.                 */ #[arg(long                            )] pub job_context   : Option<PathBuf>,
    /** The Secrets.                    */ #[arg(long                            )] pub secrets       : Option<PathBuf>,
    /** The CacheTarget.                */ #[arg(long, default_value = ":memory:")] pub cache         : CacheTarget,
    /** Disable reading from the cache. */ #[arg(long                            )] pub no_read_cache : bool,
    /** Disable writing to the cache.   */ #[arg(long                            )] pub no_write_cache: bool,
    /** Enable cache hiding.            */ #[arg(long                            )] pub hide_cache    : bool,
    /** Disable the HTTP client.        */ #[arg(long                            )] pub no_http       : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub fn r#do(self) {
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("To make the Tokio runtime");

        let (_, cleaner    ) = Cleaner   ::load_or_get_bundled(self.cleaner    ).expect("To load the Cleaner"   );
        let (_, job_context) = JobContext::load_or_default    (self.job_context).expect("To load the JobContext");
        let http_client      = HttpClient::default();
        let cache_client     = runtime.block_on(CacheClient::new(self.cache));

        let job = Job {
            context: job_context,
            cleaner: cleaner.borrowed(),
            secrets: &Secrets::load_or_default(self.secrets).expect("To load the Secrets"),
            thread_hider: None,
            runtime_handle: runtime.handle().clone(),
            http_client: (!self.no_http).then_some(&http_client),
            cache_client: &cache_client,
            cache_config: CacheConfig {
                read : !self.no_read_cache ,
                write: !self.no_write_cache,
                hide :  self.hide_cache    ,
            },
        };

        for (i, line) in (1..).zip(std::io::stdin().lines().map(Result::unwrap)) {
            cell!("{i}");

            cell!("\t{:.2}", self.bbt.bench(|| Task::try_from(&*line           )));
            cell!("\t{:.2}", self.bbt.bench(|| Task::try_from(  line.as_bytes())));

            cell!("\t{:.2}", self.bbt.bench(|| job.r#do(&*line           )));
            cell!("\t{:.2}", self.bbt.bench(|| job.r#do(  line.as_bytes())));

            println!();
        }
    }
}
