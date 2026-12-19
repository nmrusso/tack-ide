use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::{FileSystem, FilesError};

use crate::application::ports::project_files::ProjectFiles;
use crate::domain::types::assist_error::AssistError;

/// `ProjectFiles` over the Files module's contract (its `FileSystem` port): paths are resolved
/// by the filesystem (`..` and symlinks) and must stay inside the canonical root.
pub(crate) struct ModuleProjectFiles {
    files: Arc<dyn FileSystem>,
}

impl ModuleProjectFiles {
    pub(crate) fn new(files: Arc<dyn FileSystem>) -> Self {
        Self { files }
    }

    /// `path` resolved, inside `root`, an existing file (not a folder): its canonical path.
    fn existing_file(&self, root: &Path, path: &str) -> Result<PathBuf, AssistError> {
        let requested = root.join(path.trim());
        let canonical = self
            .files
            .canonicalize(&requested)
            .map_err(|error| failure(path, error))?;
        if !canonical.starts_with(root) {
            return Err(AssistError::OutsideRoot(path.to_owned()));
        }
        match self
            .files
            .entry_metadata(&canonical)
            .map_err(|error| failure(path, error))?
        {
            Some(metadata) if !metadata.is_directory() => Ok(canonical),
            _ => Err(AssistError::NotFound(path.to_owned())),
        }
    }
}

impl ProjectFiles for ModuleProjectFiles {
    fn canonical_root(&self, root: &Path) -> Result<PathBuf, AssistError> {
        let shown = root.display().to_string();
        let canonical = self
            .files
            .canonicalize(root)
            .map_err(|error| failure(&shown, error))?;
        match self
            .files
            .entry_metadata(&canonical)
            .map_err(|error| failure(&shown, error))?
        {
            Some(metadata) if metadata.is_directory() => Ok(canonical),
            _ => Err(AssistError::NotFound(shown)),
        }
    }

    fn file_in_root(&self, root: &Path, path: &str) -> Result<String, AssistError> {
        let file = self.existing_file(root, path)?;
        // `/`-separated on every system, as the UI names a file of the root (`src/lib.rs`).
        file.strip_prefix(root)
            .ok()
            .and_then(|relative| {
                relative
                    .components()
                    .map(|part| part.as_os_str().to_str())
                    .collect::<Option<Vec<_>>>()
            })
            .map(|parts| parts.join("/"))
            .ok_or_else(|| AssistError::OutsideRoot(path.to_owned()))
    }

    fn read_text(&self, root: &Path, path: &str, max_bytes: u64) -> Result<String, AssistError> {
        let unusable = |reason: String| AssistError::UnusableMention {
            path: path.to_owned(),
            reason,
        };
        let bytes = self
            .files
            .read_text_capped(root, Path::new(path.trim()), max_bytes)
            .map_err(|error| match error {
                FilesError::OutsideRoot(_) => AssistError::OutsideRoot(path.to_owned()),
                FilesError::TooLarge { .. } => {
                    unusable(format!("it is larger than {} KiB", max_bytes / 1024))
                }
                other => failure(path, other),
            })?;
        if bytes.contains(&0) {
            return Err(unusable("it is a binary file".to_owned()));
        }
        String::from_utf8(bytes).map_err(|_| unusable("it is not UTF-8 text".to_owned()))
    }
}

/// A filesystem failure about `path`: missing is `NotFound`; anything else cannot be read, with
/// the failure as its cause.
fn failure(path: &str, error: FilesError) -> AssistError {
    match error {
        FilesError::NotFound(_) | FilesError::NotADirectory(_) | FilesError::NotAFile(_) => {
            AssistError::NotFound(path.to_owned())
        }
        other => AssistError::Unreadable {
            path: path.to_owned(),
            source: Box::new(other),
        },
    }
}
