use std::path::Path;
use std::sync::Arc;

use files::{FileSystem, FilesError};
use shared::FailureCause;

use crate::application::ports::artifact_files::ArtifactFiles;
use crate::domain::model::listing_budget::ListingBudget;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::services::ticket_detector;
use crate::domain::types::artifact_limits::{
    MAX_FILE_BYTES, MAX_PATH_BYTES, MAX_WALK_DEPTH, MAX_WALK_FILES,
};
use crate::domain::types::feature_folder::FeatureFolder;
use crate::domain::types::workflow_error::WorkflowError;

/// `ArtifactFiles` over the Files module's contract (its `FileSystem` port). Reads stay inside
/// the root even through symlinks; listings do not follow symlinked folders and never list
/// `.git`. One file, one walk and one answer are bounded by `artifact_limits`.
pub(crate) struct ModuleArtifactFiles {
    files: Arc<dyn FileSystem>,
}

impl ModuleArtifactFiles {
    pub(crate) fn new(files: Arc<dyn FileSystem>) -> Self {
        Self { files }
    }

    /// A file entry that leads to a file: not a broken symlink.
    fn leads_to_a_file(&self, path: &Path, symlink: bool) -> bool {
        !symlink || self.files.canonicalize(path).is_ok()
    }
}

/// A folder a walk still has to list. Only its name is kept: a walk goes into the folder found
/// last, so the path of the one listed before still starts with this one's parent.
struct PendingFolder {
    parent_len: usize,
    name: String,
    depth: usize,
}

impl ArtifactFiles for ModuleArtifactFiles {
    fn read_text(
        &self,
        root: &Path,
        path: &RelativeArtifactPath,
    ) -> Result<Option<String>, WorkflowError> {
        let read = self
            .files
            .read_text_capped(root, Path::new(path.as_str()), MAX_FILE_BYTES);
        let bytes = if_there(root, path, read)?;
        Ok(bytes.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    fn file_exists(&self, root: &Path, path: &RelativeArtifactPath) -> Result<bool, WorkflowError> {
        // Opened as a read would (inside the root, a regular file), nothing taken from it.
        let opened = self.files.read_head(root, Path::new(path.as_str()), 0);
        Ok(if_there(root, path, opened)?.is_some())
    }

    fn list_files(
        &self,
        root: &Path,
        dir: &str,
        max_depth: Option<usize>,
        wanted: &dyn Fn(&str) -> bool,
        budget: &mut ListingBudget,
    ) -> Result<Vec<String>, WorkflowError> {
        let mut here = if dir.is_empty() {
            String::new()
        } else {
            RelativeArtifactPath::new(dir)?.as_str().to_owned()
        };
        let max_depth = max_depth.unwrap_or(MAX_WALK_DEPTH).min(MAX_WALK_DEPTH);
        if max_depth == 0 {
            return Ok(Vec::new());
        }
        let mut found = Vec::new();
        let (mut files_seen, mut path_bytes) = (0, 0);
        let mut pending = vec![PendingFolder {
            parent_len: here.len(),
            name: String::new(),
            depth: 0,
        }];
        'walk: while let Some(folder) = pending.pop() {
            if !budget.visit() {
                break;
            }
            here.truncate(folder.parent_len);
            if !folder.name.is_empty() {
                here = child(&here, &folder.name);
            }
            let dir_path = root.join(&here);
            let entries = match self.files.list_directory(&dir_path) {
                Ok(entries) => entries,
                Err(error) if is_missing(&error) => continue,
                Err(error) => return Err(io_error(&dir_path, error)),
            };
            for entry in entries {
                if entry.is_git_metadata() {
                    continue;
                }
                if !budget.visit() {
                    break 'walk;
                }
                if entry.is_directory() {
                    if !entry.symlink && folder.depth + 1 < max_depth {
                        pending.push(PendingFolder {
                            parent_len: here.len(),
                            name: entry.name,
                            depth: folder.depth + 1,
                        });
                    }
                    continue;
                }
                files_seen += 1;
                if files_seen > MAX_WALK_FILES {
                    budget.leave_out();
                    break 'walk;
                }
                let path = child(&here, &entry.name);
                if !wanted(&path) || !self.leads_to_a_file(&entry.path, entry.symlink) {
                    continue;
                }
                path_bytes += path.len();
                if path_bytes > MAX_PATH_BYTES {
                    budget.leave_out();
                    break 'walk;
                }
                found.push(path);
            }
        }
        found.sort();
        Ok(found)
    }

    fn any_folder_holds(
        &self,
        root: &Path,
        dir: &str,
        names: &[&str],
    ) -> Result<bool, WorkflowError> {
        let dir_path = root.join(RelativeArtifactPath::new(dir)?.as_str());
        let entries = match self.files.list_directory(&dir_path) {
            Ok(entries) => entries,
            Err(error) if is_missing(&error) => return Ok(false),
            Err(error) => return Err(io_error(&dir_path, error)),
        };
        let holds = |folder: &Path| {
            names.iter().any(|name| {
                let path = folder.join(name);
                match self.files.entry_metadata(&path) {
                    Ok(Some(metadata)) => {
                        !metadata.is_directory() && self.leads_to_a_file(&path, metadata.symlink)
                    }
                    _ => false,
                }
            })
        };
        Ok(entries
            .iter()
            .filter(|entry| !entry.is_git_metadata() && entry.is_directory() && !entry.symlink)
            .any(|entry| holds(&entry.path)))
    }

    fn list_folders(&self, root: &Path, dir: &str) -> Result<Vec<FeatureFolder>, WorkflowError> {
        let dir_path = root.join(RelativeArtifactPath::new(dir)?.as_str());
        let entries = match self.files.list_directory(&dir_path) {
            Ok(entries) => entries,
            Err(error) if is_missing(&error) => return Ok(Vec::new()),
            Err(error) => return Err(io_error(&dir_path, error)),
        };
        let mut folders = Vec::new();
        for entry in entries {
            if entry.is_git_metadata() || !entry.is_directory() || entry.symlink {
                continue;
            }
            folders.push(FeatureFolder {
                modified_ms: self.latest_change(&entry.path),
                name: entry.name,
            });
        }
        folders.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(folders)
    }

    fn find_folder(
        &self,
        root: &Path,
        dir: &str,
        name: &str,
    ) -> Result<Option<FeatureFolder>, WorkflowError> {
        if !ticket_detector::is_folder_name(name) || name == ".git" {
            return Ok(None);
        }
        let dir_path = if dir.is_empty() {
            root.to_path_buf()
        } else {
            root.join(RelativeArtifactPath::new(dir)?.as_str())
        };
        let path = dir_path.join(name);
        let metadata = match self.files.entry_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if is_missing(&error) => return Ok(None),
            Err(error) => return Err(io_error(&path, error)),
        };
        Ok(metadata
            .filter(|metadata| metadata.is_directory() && !metadata.symlink)
            .map(|_| FeatureFolder {
                modified_ms: self.latest_change(&path),
                name: name.to_owned(),
            }))
    }
}

impl ModuleArtifactFiles {
    /// The latest modification of `folder` and the entries directly in it (0 when unknown).
    fn latest_change(&self, folder: &Path) -> u64 {
        let modified = |path: &Path| {
            self.files
                .entry_metadata(path)
                .ok()
                .flatten()
                .map_or(0, |metadata| metadata.modified_ms)
        };
        let inside = self
            .files
            .list_directory(folder)
            .unwrap_or_default()
            .iter()
            .map(|entry| modified(&entry.path))
            .max()
            .unwrap_or(0);
        modified(folder).max(inside)
    }
}

/// `name` in the folder `dir` (`dir` empty = the root).
fn child(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// What was read of the file at `path` under `root`; `None` when there is no such file.
fn if_there(
    root: &Path,
    path: &RelativeArtifactPath,
    read: Result<Vec<u8>, FilesError>,
) -> Result<Option<Vec<u8>>, WorkflowError> {
    match read {
        Ok(bytes) => Ok(Some(bytes)),
        Err(FilesError::NotAFile(_)) => Ok(None),
        Err(error) if is_missing(&error) => Ok(None),
        Err(FilesError::OutsideRoot(_)) => {
            Err(WorkflowError::PathOutsideRoot(path.as_str().to_owned()))
        }
        Err(FilesError::TooLarge { size, .. }) => Err(WorkflowError::TooLarge {
            path: path.as_str().to_owned(),
            bytes: size,
        }),
        Err(error) => Err(io_error(&root.join(path.as_str()), error)),
    }
}

fn is_missing(error: &FilesError) -> bool {
    matches!(
        error,
        FilesError::NotFound(_) | FilesError::NotADirectory(_)
    )
}

fn io_error(path: &Path, error: FilesError) -> WorkflowError {
    WorkflowError::Io {
        path: path.display().to_string(),
        source: FailureCause::new(error),
    }
}
