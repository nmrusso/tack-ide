use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use shared::MutexExt;

/// The files the latest listing of each working tree returned: the only ones that may be read
/// (reading is never a way to open an arbitrary file).
#[derive(Debug, Default)]
pub(crate) struct ListedPaths {
    by_root: Mutex<HashMap<Option<PathBuf>, HashSet<PathBuf>>>,
}

impl ListedPaths {
    /// What the listing for `root` returned replaces what its previous one did.
    pub(crate) fn record(&self, root: Option<&Path>, paths: impl IntoIterator<Item = PathBuf>) {
        self.by_root
            .lock_unpoisoned()
            .insert(root.map(Path::to_path_buf), paths.into_iter().collect());
    }

    /// Drops what the listing for `root` returned (its working tree is no longer followed).
    pub(crate) fn forget(&self, root: Option<&Path>) {
        self.by_root
            .lock_unpoisoned()
            .remove(&root.map(Path::to_path_buf));
    }

    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.by_root
            .lock_unpoisoned()
            .values()
            .any(|paths| paths.contains(path))
    }
}
