use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Asks a running request to stop. Clones share the flag: the one who cancels and the run that
/// watches it hold the same one.
#[derive(Debug, Clone, Default)]
pub struct AssistCancellation {
    cancelled: Arc<AtomicBool>,
}

impl AssistCancellation {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_clone_sees_the_cancellation() {
        let cancellation = AssistCancellation::default();
        let watched = cancellation.clone();
        assert!(!watched.is_cancelled());

        cancellation.cancel();

        assert!(watched.is_cancelled());
    }
}
