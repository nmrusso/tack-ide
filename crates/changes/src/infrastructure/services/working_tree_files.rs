use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::file_content::FileContent;

/// What is on disk at a path of a worktree.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WorkingTreeBytes {
    /// No file there (nothing, a folder, a broken symlink).
    Missing,
    Read(Vec<u8>),
    /// Over `FileContent::MAX_TEXT_BYTES`: not read.
    TooLarge {
        size: u64,
    },
}

/// Reads files of a worktree from disk, never outside it: a path that resolves (through a
/// symlink) out of the worktree root is refused.
#[derive(Debug, Default)]
pub(crate) struct WorkingTreeFiles;

impl WorkingTreeFiles {
    /// The file's content; `Missing` when there is no file there (nothing, a folder, a broken
    /// symlink).
    pub(crate) fn read(&self, root: &Path, path: &RepoPath) -> Result<FileContent, ChangesError> {
        let Some(file) = self.resolve(root, path)? else {
            return Ok(FileContent::Missing);
        };
        Ok(match read_small(&file, path)? {
            WorkingTreeBytes::Missing => FileContent::Missing,
            WorkingTreeBytes::Read(bytes) => FileContent::from_bytes(&bytes),
            WorkingTreeBytes::TooLarge { size } => FileContent::TooLarge { size },
        })
    }

    /// The raw bytes, for comparing two worktrees, up to the size `read` opens.
    pub(crate) fn bytes(
        &self,
        root: &Path,
        path: &RepoPath,
    ) -> Result<WorkingTreeBytes, ChangesError> {
        match self.resolve(root, path)? {
            Some(file) => read_small(&file, path),
            None => Ok(WorkingTreeBytes::Missing),
        }
    }

    /// The canonical path of `root/path`, checked to be inside `root`; `None` when nothing is
    /// there.
    #[expect(
        clippy::unused_self,
        reason = "a stateless reader, used through its value like its other methods"
    )]
    pub(crate) fn resolve(
        &self,
        root: &Path,
        path: &RepoPath,
    ) -> Result<Option<PathBuf>, ChangesError> {
        let root = dunce::canonicalize(root).map_err(|error| ChangesError::Inaccessible {
            path: root.display().to_string(),
            reason: error.to_string(),
        })?;
        let file = match dunce::canonicalize(root.join(path.as_str())) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotADirectory => return Ok(None),
            Err(error) => return Err(inaccessible(path, &error)),
        };
        if file.starts_with(&root) {
            Ok(Some(file))
        } else {
            Err(ChangesError::PathOutsideWorktree(path.to_string()))
        }
    }
}

/// `file` (the resolved `path`) when it is a regular file of `FileContent::MAX_TEXT_BYTES` at most;
/// never more than that is in memory, even if it grows meanwhile.
fn read_small(file: &Path, path: &RepoPath) -> Result<WorkingTreeBytes, ChangesError> {
    let failed = |error: io::Error| match error.kind() {
        io::ErrorKind::NotFound => Ok(WorkingTreeBytes::Missing),
        _ => Err(inaccessible(path, &error)),
    };
    let metadata = match fs::metadata(file) {
        Ok(metadata) => metadata,
        Err(error) => return failed(error),
    };
    if !metadata.is_file() {
        return Ok(WorkingTreeBytes::Missing);
    }
    let size = metadata.len();
    if size > FileContent::MAX_TEXT_BYTES {
        return Ok(WorkingTreeBytes::TooLarge { size });
    }
    let mut bytes = Vec::new();
    let read = File::open(file).and_then(|file| {
        file.take(FileContent::MAX_TEXT_BYTES + 1)
            .read_to_end(&mut bytes)
    });
    match read {
        Ok(read) if read as u64 > FileContent::MAX_TEXT_BYTES => {
            Ok(WorkingTreeBytes::TooLarge { size: read as u64 })
        }
        Ok(_) => Ok(WorkingTreeBytes::Read(bytes)),
        Err(error) => failed(error),
    }
}

fn inaccessible(path: &RepoPath, error: &io::Error) -> ChangesError {
    ChangesError::Inaccessible {
        path: path.to_string(),
        reason: error.to_string(),
    }
}
