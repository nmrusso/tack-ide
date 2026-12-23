use shared::Timestamp;

/// What the disk says of a subagent, read when its silence or its stall is checked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TranscriptRecord {
    /// When its transcript was last written; `None` if it does not exist.
    pub last_write: Option<Timestamp>,
    /// When Claude recorded that it finished (`agent-<id>.meta.json`); `None` while it does
    /// not say so, or when that was not looked at.
    pub finished_at: Option<Timestamp>,
}
