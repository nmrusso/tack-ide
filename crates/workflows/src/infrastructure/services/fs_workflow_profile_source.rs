use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::{FileSystem, FilesError};
use shared::FailureCause;

use crate::application::ports::workflow_profile_source::WorkflowProfileSource;
use crate::domain::types::workflow_error::WorkflowError;

/// The largest profile read, in bytes.
const MAX_PROFILE_BYTES: u64 = 256 * 1024;

/// `WorkflowProfileSource` on the local filesystem: `<root>/<file>`. The repository decides what
/// is there: it is read through the Files module's contract (a regular file inside the root,
/// symlinks followed, up to `MAX_PROFILE_BYTES`), and written only in a folder inside the root.
pub(crate) struct FsWorkflowProfileSource {
    files: Arc<dyn FileSystem>,
}

impl FsWorkflowProfileSource {
    pub(crate) fn new(files: Arc<dyn FileSystem>) -> Self {
        Self { files }
    }

    /// The canonical path of the folder `dir` of `root`, created when nothing is there.
    fn folder_inside(&self, root: &Path, dir: &Path) -> Result<PathBuf, WorkflowError> {
        let outside = || WorkflowError::PathOutsideRoot(dir.display().to_string());
        let failed = |error: FilesError| WorkflowError::Io {
            path: dir.display().to_string(),
            source: FailureCause::new(error),
        };
        if self.files.entry_metadata(dir).map_err(failed)?.is_none() {
            fs::create_dir_all(dir).map_err(|error| io_error(dir, error))?;
        }
        let folder = match self.files.canonicalize(dir) {
            Ok(folder) => folder,
            // A link to nothing: what it names is not a folder of the root.
            Err(FilesError::NotFound(_)) => return Err(outside()),
            Err(error) => return Err(failed(error)),
        };
        if folder.starts_with(self.files.canonicalize(root).map_err(failed)?) {
            Ok(folder)
        } else {
            Err(outside())
        }
    }
}

impl WorkflowProfileSource for FsWorkflowProfileSource {
    fn read(&self, root: &Path, file: &str) -> Result<Option<String>, WorkflowError> {
        let read = self
            .files
            .read_text_capped(root, Path::new(file), MAX_PROFILE_BYTES);
        match read {
            Ok(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| WorkflowError::InvalidProfile(format!("`{file}` is not UTF-8 text"))),
            Err(FilesError::NotFound(_)) => Ok(None),
            Err(FilesError::OutsideRoot(_)) => Err(WorkflowError::PathOutsideRoot(file.to_owned())),
            Err(FilesError::TooLarge { size, .. }) => Err(WorkflowError::TooLarge {
                path: file.to_owned(),
                bytes: size,
            }),
            Err(error) => Err(WorkflowError::Io {
                path: root.join(file).display().to_string(),
                source: FailureCause::new(error),
            }),
        }
    }

    fn create(&self, root: &Path, file: &str, text: &str) -> Result<(), WorkflowError> {
        if !root.is_dir() {
            return Err(WorkflowError::NotFound(root.display().to_string()));
        }
        let path = root.join(file);
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(WorkflowError::PathOutsideRoot(file.to_owned()));
        };
        // `create_new`: an existing profile is never truncated, even in a race, and a link there
        // is not followed.
        let target = self.folder_inside(root, dir)?.join(name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)
            .map_err(|error| match error.kind() {
                io::ErrorKind::AlreadyExists => {
                    WorkflowError::ProfileAlreadyExists(path.display().to_string())
                }
                _ => io_error(&path, error),
            })?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| io_error(&path, error))
    }
}

fn io_error(path: &Path, error: io::Error) -> WorkflowError {
    WorkflowError::Io {
        path: path.display().to_string(),
        source: FailureCause::new(error),
    }
}
