use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// How much one terminal has printed, as a sign of activity: it grows while the process prints.
///
/// A chunk the page has no room for yet holds the process back, which is not being quiet: each
/// look at the count while a chunk waits adds one to it.
#[derive(Debug, Default)]
pub(crate) struct OutputCount {
    bytes: AtomicU64,
    sending: AtomicBool,
}

impl OutputCount {
    pub(crate) fn start_sending(&self, size: usize) {
        let size = u64::try_from(size).unwrap_or(u64::MAX);
        self.bytes.fetch_add(size, Ordering::Relaxed);
        self.sending.store(true, Ordering::Relaxed);
    }

    pub(crate) fn sent(&self) {
        self.sending.store(false, Ordering::Relaxed);
    }

    /// The count now.
    pub(crate) fn look(&self) -> u64 {
        if self.sending.load(Ordering::Relaxed) {
            self.bytes.fetch_add(1, Ordering::Relaxed);
        }
        self.bytes.load(Ordering::Relaxed)
    }
}
