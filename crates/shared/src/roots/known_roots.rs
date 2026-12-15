use std::path::Path;

/// Port: the folders the UI may ask modules about — the open projects' roots and the folders
/// the live sessions work in (a worktree included). Anything else is refused: a webview must
/// not read or watch arbitrary folders.
pub trait KnownRoots: Send + Sync {
    /// Whether `path` (absolute) is one of those folders or inside one.
    fn contains(&self, path: &Path) -> bool;
}
