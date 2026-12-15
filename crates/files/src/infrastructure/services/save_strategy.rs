use crate::infrastructure::services::file_ownership::FileOwnership;

/// How a save writes an existing file: a replacement renamed over it (atomic) only when the
/// replacement can stand in for it unnoticed, in place otherwise (it keeps its inode: its
/// owner, its hard links and its extended attributes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStrategy {
    /// The replacement, as created, has the file's owner and group.
    Atomic,
    /// The replacement was given the file's group (its owner belongs to it), then renamed.
    GroupThenAtomic,
    /// Truncate and write the file itself.
    InPlace,
}

impl SaveStrategy {
    /// The strategy for `file`, whose replacement is created owned by `creator` (`uid`, `gid`:
    /// the owner new files get). `can_set_group` gives the replacement the file's group and
    /// tells whether it could; it is asked only when the groups differ.
    pub fn choose(
        file: FileOwnership,
        creator: (u32, u32),
        can_set_group: impl FnOnce() -> bool,
    ) -> Self {
        let (uid, gid) = creator;
        // A replacement would leave the other names of a hard-linked file with the old bytes,
        // and only a privileged process may give a file to another user.
        if file.links > 1 || file.uid != uid {
            return Self::InPlace;
        }
        if file.gid == gid {
            return Self::Atomic;
        }
        if can_set_group() {
            Self::GroupThenAtomic
        } else {
            Self::InPlace
        }
    }

    pub fn is_atomic(self) -> bool {
        !matches!(self, Self::InPlace)
    }
}
