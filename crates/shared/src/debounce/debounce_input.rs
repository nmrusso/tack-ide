use std::sync::mpsc::Sender;

/// What a `Debouncer`'s thread receives.
#[derive(Debug)]
pub(crate) enum DebounceMessage<T> {
    Item(T),
    Stop,
}

/// The sending end of a `Debouncer`: clone it into whatever produces the items (a file-watch
/// callback, another thread). Cheap to clone; it does not keep the debouncer running.
#[derive(Debug)]
pub struct DebounceInput<T> {
    sender: Sender<DebounceMessage<T>>,
}

impl<T> DebounceInput<T> {
    pub(crate) const fn new(sender: Sender<DebounceMessage<T>>) -> Self {
        Self { sender }
    }

    /// Queues `item` for the next batch; `false` once the debouncer has stopped.
    pub fn send(&self, item: T) -> bool {
        self.sender.send(DebounceMessage::Item(item)).is_ok()
    }

    /// Asks the debouncer's thread to end, dropping a pending batch.
    pub(crate) fn stop(&self) {
        self.sender.send(DebounceMessage::Stop).ok();
    }
}

impl<T> Clone for DebounceInput<T> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}
