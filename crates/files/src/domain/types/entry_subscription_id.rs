/// One subscription to an `EntryWatcher`, to end it with (`unsubscribe`). Unique within the
/// watcher that handed it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntrySubscriptionId(u64);

impl EntrySubscriptionId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }
}
