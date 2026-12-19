use std::path::{Path, PathBuf};

use crate::application::ports::workflow_profile_source::WorkflowProfileSource;
use crate::domain::types::profile_file::{PROFILE_FILE, PROFILE_FILES};
use crate::domain::types::workflow_error::WorkflowError;

/// A repository's own profile file: which one is in effect (`PROFILE_FILE` wins over
/// `LEGACY_PROFILE_FILE`) and its text.
pub(crate) struct RepoProfile {
    /// The file in effect, relative to the root (one of `PROFILE_FILES`).
    pub(crate) file: &'static str,
    pub(crate) text: String,
}

impl RepoProfile {
    /// The profile file in effect at `root`, if the repository has one.
    pub(crate) fn read(
        source: &dyn WorkflowProfileSource,
        root: &Path,
    ) -> Result<Option<Self>, WorkflowError> {
        for file in PROFILE_FILES {
            if let Some(text) = source.read(root, file)? {
                return Ok(Some(Self { file, text }));
            }
        }
        Ok(None)
    }

    /// Absolute path of the profile file in effect at `root`; without one, where a new profile
    /// is written.
    pub(crate) fn path(
        source: &dyn WorkflowProfileSource,
        root: &Path,
    ) -> Result<PathBuf, WorkflowError> {
        let file = Self::read(source, root)?.map_or(PROFILE_FILE, |profile| profile.file);
        Ok(Self::file_in(root, file))
    }

    /// `file` (`/`-separated, relative) in `root`, with the system's separators
    /// (`C:\\repo\\.tack\\workflow.toml` on Windows).
    pub(crate) fn file_in(root: &Path, file: &str) -> PathBuf {
        let mut path = root.to_path_buf();
        path.extend(file.split('/').filter(|part| !part.is_empty()));
        path
    }

    /// Writes a new profile at `root` (always `PROFILE_FILE`); never overwrites one.
    pub(crate) fn create(
        source: &dyn WorkflowProfileSource,
        root: &Path,
        text: &str,
    ) -> Result<(), WorkflowError> {
        source.create(root, PROFILE_FILE, text)
    }
}
