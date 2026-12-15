use std::path::{Path, PathBuf};

use crate::domain::types::folder_listing::FolderListing;

/// Port: the files run configurations are detected from (read-only). Paths are relative to the
/// worktree (`""`: the worktree itself); what a link or a `..` takes out of it is not read nor
/// listed.
pub trait RunSourceFiles: Send + Sync {
    /// The text of a file (`None`: missing, outside, not text, or too big to be a manifest).
    fn read(&self, worktree: &Path, path: &str) -> Option<String>;

    fn exists(&self, worktree: &Path, path: &str) -> bool;

    /// The folder `dir` really is, links resolved (`None`: missing or outside).
    fn folder(&self, worktree: &Path, dir: &str) -> Option<PathBuf>;

    /// The folders in `dir` (none when it is not a folder).
    fn subdirs(&self, worktree: &Path, dir: &str) -> FolderListing;

    /// The files in `dir`.
    fn files(&self, worktree: &Path, dir: &str) -> FolderListing;
}
