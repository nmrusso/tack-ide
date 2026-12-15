/// A file's raw content as read from disk, with its modification time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileBytes {
    pub bytes: Vec<u8>,
    /// Milliseconds since the Unix epoch.
    pub modified_ms: u64,
}
