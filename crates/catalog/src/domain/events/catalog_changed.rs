use std::path::PathBuf;

/// A followed catalog folder changed on disk (a skill, command or agent was added, edited or
/// removed, or a plugin was enabled or installed): listings of that scope are stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogChanged {
    /// The working tree whose own definitions changed; `None` for the user's (every listing).
    pub root: Option<PathBuf>,
}
