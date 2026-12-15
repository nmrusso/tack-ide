//! Breaks the rule: application asks another module's handlers (a qualified path in code).
pub(crate) struct SessionCounter {
    other: other::wiring::OtherHandlers,
}

impl SessionCounter {
    pub(crate) fn count(&self) -> usize {
        self.other.count
    }
}
