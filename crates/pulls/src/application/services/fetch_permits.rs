use std::sync::{Condvar, Mutex, PoisonError};

use shared::MutexExt;

/// At most `capacity` host calls at a time across the module: whoever asks for one more waits.
pub(crate) struct FetchPermits {
    in_use: Mutex<usize>,
    released: Condvar,
    capacity: usize,
}

/// One host call's place; released when dropped.
pub(crate) struct FetchPermit<'a> {
    permits: &'a FetchPermits,
}

impl FetchPermits {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            in_use: Mutex::new(0),
            released: Condvar::new(),
            capacity: capacity.max(1),
        }
    }

    /// Waits for a free place.
    pub(crate) fn acquire(&self) -> FetchPermit<'_> {
        let mut in_use = self.in_use.lock_unpoisoned();
        while *in_use >= self.capacity {
            in_use = self
                .released
                .wait(in_use)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *in_use += 1;
        FetchPermit { permits: self }
    }
}

impl Drop for FetchPermit<'_> {
    fn drop(&mut self) {
        let mut in_use = self.permits.in_use.lock_unpoisoned();
        *in_use = in_use.saturating_sub(1);
        drop(in_use);
        self.permits.released.notify_one();
    }
}
