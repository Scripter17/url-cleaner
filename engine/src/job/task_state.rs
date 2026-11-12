//! [`TaskState`].

use crate::prelude::*;

/// The state of a [`Task`] being done.
#[derive(Debug)]
pub struct TaskState<'job: 'long, 'long> {
    /// [`Task::url`].
    pub url: BetterUrl,
    /// [`Task::context`].
    pub context: &'long TaskContext,
    /// The [`Job`].
    pub job: &'job Job<'job>,
    /// The [`ThreadLock`].
    pub thread_lock: Option<ThreadLock<'long>>,
}
