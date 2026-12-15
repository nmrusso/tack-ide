use std::path::Path;

use crate::domain::types::workflow_error::WorkflowError;

/// Port: where a project's workflow profile is stored: the file `file` (relative, one of
/// `PROFILE_FILES`) under the project's `root`.
pub trait WorkflowProfileSource: Send + Sync {
    /// The text of `root`/`file`; `None` when there is no such file.
    ///
    /// # Errors
    ///
    /// `PathOutsideRoot` when it links out of the root, `TooLarge` when it is larger than
    /// any profile needs, `InvalidProfile` when it is not text; a `WorkflowError` when it cannot be read.
    fn read(&self, root: &Path, file: &str) -> Result<Option<String>, WorkflowError>;

    /// Stores a new profile as `root`/`file`.
    ///
    /// # Errors
    ///
    /// `ProfileAlreadyExists` when that file already exists (it never overwrites);
    /// `PathOutsideRoot` when its folder is a link out of the root; a `WorkflowError` when it
    /// cannot be stored.
    fn create(&self, root: &Path, file: &str, text: &str) -> Result<(), WorkflowError>;
}
