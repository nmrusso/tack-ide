use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::application::ports::directory_inspector::DirectoryInspector;
use crate::domain::types::project_error::ProjectError;

/// `DirectoryInspector` on the local filesystem (`std::fs`).
#[derive(Debug, Default)]
pub(crate) struct FsDirectoryInspector;

impl DirectoryInspector for FsDirectoryInspector {
    fn canonical_directory(&self, path: &Path) -> Result<PathBuf, ProjectError> {
        let shown = path.display().to_string();
        let canonical = dunce::canonicalize(path).map_err(|error| failure(&shown, &error))?;
        let metadata = fs::metadata(&canonical).map_err(|error| failure(&shown, &error))?;
        if metadata.is_dir() {
            Ok(canonical)
        } else {
            Err(ProjectError::NotADirectory(shown))
        }
    }

    fn is_link(&self, path: &Path) -> Result<bool, ProjectError> {
        match fs::symlink_metadata(path) {
            Ok(metadata) => Ok(metadata.is_symlink()),
            Err(error) => match failure(&path.display().to_string(), &error) {
                ProjectError::PathNotFound(_) | ProjectError::NotADirectory(_) => Ok(false),
                other => Err(other),
            },
        }
    }
}

fn failure(path: &str, error: &io::Error) -> ProjectError {
    match error.kind() {
        io::ErrorKind::NotFound => ProjectError::PathNotFound(path.to_owned()),
        // A file used as a folder along the way (`notes.txt/sub`).
        io::ErrorKind::NotADirectory => ProjectError::NotADirectory(path.to_owned()),
        _ => ProjectError::Inaccessible {
            path: path.to_owned(),
            reason: error.to_string(),
        },
    }
}
