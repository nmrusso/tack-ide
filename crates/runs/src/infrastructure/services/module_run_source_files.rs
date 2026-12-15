use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::FileSystem;

use crate::application::ports::run_source_files::RunSourceFiles;
use crate::domain::types::folder_listing::FolderListing;

/// Larger manifests are not read.
const MAX_MANIFEST: u64 = 1024 * 1024;

/// `RunSourceFiles` over the Files module's contract (its `FileSystem` port). Manifests larger
/// than 1 MiB, not UTF-8, or that a link takes out of the worktree (the port's capped read
/// refuses them) are not read; folders and files are listed without hidden ones nor symlinks.
pub(crate) struct ModuleRunSourceFiles {
    files: Arc<dyn FileSystem>,
}

impl ModuleRunSourceFiles {
    pub(crate) fn new(files: Arc<dyn FileSystem>) -> Self {
        Self { files }
    }

    /// The visible entries of `dir` that are not symlinks and are folders (or not).
    fn listing(&self, worktree: &Path, dir: &str, folders: bool) -> FolderListing {
        let entries = self
            .folder(worktree, dir)
            .and_then(|folder| self.files.visible_entries(&folder).ok())
            .unwrap_or_default();
        FolderListing {
            entries: entries.len(),
            names: entries
                .into_iter()
                .filter(|entry| !entry.symlink && entry.is_directory() == folders)
                .map(|entry| entry.name)
                .collect(),
        }
    }
}

impl RunSourceFiles for ModuleRunSourceFiles {
    fn read(&self, worktree: &Path, path: &str) -> Option<String> {
        let bytes = self
            .files
            .read_text_capped(worktree, Path::new(path), MAX_MANIFEST)
            .ok()?;
        String::from_utf8(bytes).ok()
    }

    fn exists(&self, worktree: &Path, path: &str) -> bool {
        self.files.canonicalize(&worktree.join(path)).is_ok()
    }

    fn folder(&self, worktree: &Path, dir: &str) -> Option<PathBuf> {
        let root = self.files.canonicalize(worktree).ok()?;
        let folder = self.files.canonicalize(&worktree.join(dir)).ok()?;
        folder.starts_with(&root).then_some(folder)
    }

    fn subdirs(&self, worktree: &Path, dir: &str) -> FolderListing {
        self.listing(worktree, dir, true)
    }

    fn files(&self, worktree: &Path, dir: &str) -> FolderListing {
        self.listing(worktree, dir, false)
    }
}
