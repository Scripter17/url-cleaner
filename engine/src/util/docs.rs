//! Doc stuff.

#[expect(unused_imports, reason = "Used in doc comments and tests.")]
use crate::prelude::*;

/// Create a minimal [`Job`] for use in doctests.
#[macro_export]
macro_rules! doc_job {
    ($name:ident) => {
        #[cfg(feature = "tokio")]
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();

        #[cfg(feature = "http")]
        let http_client = $crate::prelude::HttpClient::default();

        #[cfg(feature = "cache")]
        let cache_client = runtime.block_on($crate::prelude::CacheClient::new(":memory:".parse().unwrap()));

        let $name = $crate::prelude::Job {
            context: Default::default(),
            cleaner: Default::default(),
            secrets: &Default::default(),
            thread_hider: None,
            #[cfg(feature = "tokio")]
            runtime_handle: runtime.handle().clone(),
            #[cfg(feature = "http")]
            http_client: Some(&http_client),
            #[cfg(feature = "cache")]
            cache_client: &cache_client,
            #[cfg(feature = "cache")]
            cache_config: Default::default(),
        };
    }
}

/// Create a minimal [`TaskState`] for use in doctests.
#[macro_export]
macro_rules! doc_ts {
    ($name:ident) => {
        $crate::doc_ts!($name, "https://example.com/");
    };
    ($name:ident, $config:expr) => {
        $crate::doc_job!(job);

        $crate::doc_ts!($name, job, $config);
    };
    ($name:ident, $job:expr, $config:expr) => {
        let $crate::prelude::Task {url, context} = $config.try_into().unwrap();

        let $name = $crate::prelude::TaskState {
            url,
            context: &context,
            job: &$job,
            thread_lock: None,
        };
    };
}
