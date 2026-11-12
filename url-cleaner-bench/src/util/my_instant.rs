//! [`MyInstant`].

use std::time::Instant;

use super::my_duration::*;

/// An [`Instant`] whose [`Self::elapsed`] returns [`MyDuration`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MyInstant(pub Instant);

impl MyInstant {
    /// [`Instant::now`].
    pub fn now() -> Self {
        Self(Instant::now())
    }

    /// [`Instant::elapsed`].
    pub fn elapsed(self) -> MyDuration {
        self.0.elapsed().into()
    }
}
