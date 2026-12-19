//! [`Job`] and co.

use crate::prelude::*;

mod job_context;
mod secrets;
mod task;
mod task_context;
mod task_state;
mod thread_hider;

pub use job_context::*;
pub use secrets::*;
pub use task::*;
pub use task_context::*;
pub use task_state::*;
pub use thread_hider::*;

/// The main entrypoint for applying [`Cleaner`]s to [`Task`]s.
#[derive(Debug)]
pub struct Job<'a> {
    /// The [`JobContext`].
    pub context: JobContext,
    /// The [`Cleaner`].
    pub cleaner: Cleaner<'a>,
    /// The [`Secrets`].
    pub secrets: &'a Secrets,
    /// The [`ThreadHider`].
    pub thread_hider: Option<std::sync::Arc<ThreadHider>>,
    /// The [`tokio::runtime::Handle`].
    #[cfg(feature = "tokio")]
    pub runtime_handle: tokio::runtime::Handle,
    /// The [`HttpClient`].
    #[cfg(feature = "http")]
    pub http_client: Option<&'a HttpClient>,
    /// The [`CacheClient`].
    #[cfg(feature = "cache")]
    pub cache_client: &'a CacheClient,
    /// The [`CacheConfig`].
    #[cfg(feature = "cache")]
    pub cache_config: CacheConfig,
}

impl<'a> Job<'a> {
    /// Do a [`Task`].
    /// # Errors
    /// If [`TryInto::try_into`] returns an error, that error is turned into a [`MakeTaskError`] and returned.
    ///
    /// If [`Cleaner::apply`] returns an error, that error is returned.
    /// # Panics
    /// If called in a thread inside Tokio runtime, may ot may not panic.
    ///
    /// Use [`std::thread::spawn`]/[`std::thread::scope`].
    pub fn r#do<T: TryInto<Task>>(&self, task: T) -> Result<(bool, BetterUrl), DoTaskError> where MakeTaskError: From<T::Error> {
        #[cfg(all(debug_assertions, feature = "tokio"))]
        self.runtime_handle.block_on(async {});

        let Task {url, context} = task.try_into().map_err(MakeTaskError::from)?;

        let mut task_state = TaskState {
            url,
            context: &context,
            job: self,
            thread_lock: None,
        };

        Ok((self.cleaner.apply(&mut task_state)?, task_state.url))
    }
}
