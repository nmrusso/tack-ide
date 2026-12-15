use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::RootAllowList;

use crate::application::ports::file_system::FileSystem;
use crate::application::validations::absolute_root_path::absolute_root_path;
use crate::domain::model::entry_name::EntryName;
use crate::domain::model::file_root::FileRoot;
use crate::domain::types::entry_metadata::EntryMetadata;
use crate::domain::types::files_error::FilesError;

/// Keeps every operation inside its root. Paths are resolved by the filesystem (`..` and
/// symlinks included) before they are compared with the root's canonical path, so neither
/// `../x` nor a symlink pointing out of the root lets anything outside it be read or changed.
///
/// - Content operations (list, read, write, search, targets of a move) follow symlinks: the
///   resolved path must be inside the root.
/// - Operations on an entry itself (rename, move, duplicate, delete, reveal) resolve its parent
///   and keep its own name: a symlink is acted on as a link, and its parent must be inside the
///   root. The root itself is never such an entry.
///
/// The paths it returns have no symlink in their folders: the ports that read and change files
/// refuse one that appears after the check, so what was checked is what is acted on.
///
/// A root itself must be one the UI may ask about (`RootAllowList`: an open project's folder or
/// a live session's).
pub(crate) struct PathGuard {
    file_system: Arc<dyn FileSystem>,
    roots: RootAllowList,
}

/// An existing entry, located without following it.
pub(crate) struct GuardedEntry {
    pub(crate) path: PathBuf,
    pub(crate) metadata: EntryMetadata,
}

impl PathGuard {
    pub(crate) fn new(file_system: Arc<dyn FileSystem>, roots: RootAllowList) -> Self {
        Self { file_system, roots }
    }

    /// The root the UI sent, canonical; it must be an existing, known folder.
    pub(crate) fn root(&self, raw: &str) -> Result<FileRoot, FilesError> {
        let root = self.existing_root(raw)?;
        if self.roots.allows(root.as_path()) {
            Ok(root)
        } else {
            Err(FilesError::UnknownRoot(raw.to_owned()))
        }
    }

    /// The root the UI sent, canonical, known or not (to release what was taken while it was).
    pub(crate) fn existing_root(&self, raw: &str) -> Result<FileRoot, FilesError> {
        let requested = absolute_root_path(raw)?;
        let canonical = self.file_system.canonicalize(&requested)?;
        let metadata = self.metadata(&canonical)?;
        if !metadata.is_directory() {
            return Err(FilesError::NotADirectory(raw.to_owned()));
        }
        FileRoot::new(canonical)
    }

    /// `raw` resolved through every symlink; it must exist inside the root.
    pub(crate) fn existing(&self, root: &FileRoot, raw: &str) -> Result<PathBuf, FilesError> {
        let canonical = self.file_system.canonicalize(&root.resolve(raw))?;
        if root.contains(&canonical) {
            Ok(canonical)
        } else {
            Err(FilesError::OutsideRoot(raw.to_owned()))
        }
    }

    /// `raw` resolved like `existing`, and it must be a folder.
    pub(crate) fn existing_directory(
        &self,
        root: &FileRoot,
        raw: &str,
    ) -> Result<PathBuf, FilesError> {
        let directory = self.existing(root, raw)?;
        if self.metadata(&directory)?.is_directory() {
            Ok(directory)
        } else {
            Err(FilesError::NotADirectory(raw.to_owned()))
        }
    }

    /// `raw` resolved like `existing`, and it must be a file.
    pub(crate) fn existing_file(
        &self,
        root: &FileRoot,
        raw: &str,
    ) -> Result<GuardedEntry, FilesError> {
        let path = self.existing(root, raw)?;
        let metadata = self.metadata(&path)?;
        if metadata.is_directory() {
            Err(FilesError::NotAFile(raw.to_owned()))
        } else {
            Ok(GuardedEntry { path, metadata })
        }
    }

    /// The entry at `raw` itself (not followed if it is a symlink): its canonical parent must be
    /// inside the root, and it must not be the root.
    pub(crate) fn entry(&self, root: &FileRoot, raw: &str) -> Result<GuardedEntry, FilesError> {
        let requested = root.resolve(raw);
        let (Some(parent), Some(name)) = (requested.parent(), requested.file_name()) else {
            // `/` or a path ending in `..`: resolved, it can only be the root or above it.
            return Err(self.not_an_entry(root, raw, &requested));
        };
        let parent = self.file_system.canonicalize(parent)?;
        let path = parent.join(name);
        if root.is_root(&path) {
            return Err(FilesError::RootNotModifiable(raw.to_owned()));
        }
        if !root.contains(&parent) {
            return Err(FilesError::OutsideRoot(raw.to_owned()));
        }
        let metadata = self.metadata(&path)?;
        Ok(GuardedEntry { path, metadata })
    }

    /// Where a new entry called `name` goes in the folder `parent`: the folder must be inside
    /// the root and nothing may be there yet.
    pub(crate) fn new_entry(
        &self,
        root: &FileRoot,
        parent: &str,
        name: &str,
    ) -> Result<PathBuf, FilesError> {
        let name = EntryName::try_from(name)?;
        let parent = self.existing_directory(root, parent)?;
        self.vacant(parent.join(name.as_str()))
    }

    /// `path` when nothing is there; `AlreadyExists` otherwise.
    pub(crate) fn vacant(&self, path: PathBuf) -> Result<PathBuf, FilesError> {
        match self.file_system.entry_metadata(&path)? {
            None => Ok(path),
            Some(_) => Err(FilesError::AlreadyExists(path.display().to_string())),
        }
    }

    fn metadata(&self, path: &Path) -> Result<EntryMetadata, FilesError> {
        self.file_system
            .entry_metadata(path)?
            .ok_or_else(|| FilesError::NotFound(path.display().to_string()))
    }

    fn not_an_entry(&self, root: &FileRoot, raw: &str, requested: &Path) -> FilesError {
        match self.file_system.canonicalize(requested) {
            Ok(canonical) if root.is_root(&canonical) => {
                FilesError::RootNotModifiable(raw.to_owned())
            }
            Ok(_) => FilesError::OutsideRoot(raw.to_owned()),
            Err(error) => error,
        }
    }
}
