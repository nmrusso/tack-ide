use crate::domain::types::entry_kind::EntryKind;

/// What the filesystem says about one entry, without following it if it is a symlink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryMetadata {
    /// The kind of the entry, or of its target when it is a symlink (`File` when broken).
    pub kind: EntryKind,
    /// The entry itself is a symlink.
    pub symlink: bool,
    /// Size in bytes (of the target when it is a symlink; 0 when broken).
    pub size: u64,
    /// Last modification, milliseconds since the Unix epoch.
    pub modified_ms: u64,
}

impl EntryMetadata {
    pub fn is_directory(&self) -> bool {
        self.kind == EntryKind::Directory
    }
}
