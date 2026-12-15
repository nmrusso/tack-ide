/// How far the followed entries of a root are watched (`FileWatcher::watch_entries`). A
/// repository decides what is under them, links included, and every watched folder takes one of
/// the watches all the user's programs share.
///
/// Folders of the root itself and folders reached through a symlink are counted apart, so a link
/// to a large tree never takes the room of the root's own folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchLimits {
    /// Most folders watched without going through a symlink.
    pub folders: usize,
    /// How many levels of folders are watched, an entry being the first.
    pub depth: usize,
    /// Most folders watched through a symlink.
    pub linked_folders: usize,
    /// How many levels of folders are watched from a symlink on, its target being the first.
    pub linked_depth: usize,
}

impl WatchLimits {
    /// The app's limits. The root's own folders get room for a monorepo's thousands of ticket
    /// folders (as many as the files an artifact listing returns, and deeper than it looks);
    /// linked ones for a large collection of skills (the catalog looks 4 levels down at most).
    pub const DEFAULT: Self = Self {
        folders: 20_000,
        depth: 16,
        linked_folders: 2_000,
        linked_depth: 6,
    };
}
