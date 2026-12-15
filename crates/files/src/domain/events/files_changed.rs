use std::path::PathBuf;

use crate::domain::model::file_root::FileRoot;

/// Something changed on disk under a watched root (debounced: one event per burst of changes).
///
/// `paths` are the entries that changed (created, modified, removed or renamed). When too many
/// changed, or the watcher lost track, it is just the root: refresh everything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesChanged {
    pub root: FileRoot,
    pub paths: Vec<PathBuf>,
}
