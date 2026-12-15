/// What became of a request a session received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestReception {
    /// It is pending now.
    Taken,
    /// It was pending already (the same request twice): nothing changed.
    AlreadyPending,
    /// Its call finished after it fired (answered in the terminal first): not taken.
    AlreadyAnswered,
}

impl RequestReception {
    /// It is pending now, whether it was taken now or before.
    pub fn is_pending(self) -> bool {
        matches!(self, Self::Taken | Self::AlreadyPending)
    }

    /// It was taken now: the pending requests changed.
    pub fn is_taken(self) -> bool {
        matches!(self, Self::Taken)
    }
}
