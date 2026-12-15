use std::path::Path;

use crate::domain::model::listing_budget::ListingBudget;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::types::feature_folder::FeatureFolder;
use crate::domain::types::workflow_error::WorkflowError;

/// Port: reading the artifact files of a working tree (implemented over the Files module's
/// `FileSystem`).
pub trait ArtifactFiles: Send + Sync {
    /// The text of `path` under `root` (invalid UTF-8 replaced); `None` when there is no such file.
    ///
    /// # Errors
    ///
    /// `PathOutsideRoot` when the file resolves (through a symlink) outside `root`; `TooLarge` over
    /// the adapter's limit.
    fn read_text(
        &self,
        root: &Path,
        path: &RelativeArtifactPath,
    ) -> Result<Option<String>, WorkflowError>;

    /// Whether `path` under `root` is a file, without reading what it holds.
    ///
    /// # Errors
    ///
    /// `PathOutsideRoot` as `read_text`; a `WorkflowError` when it cannot be opened.
    fn file_exists(&self, root: &Path, path: &RelativeArtifactPath) -> Result<bool, WorkflowError>;

    /// The files under `root/dir` (`dir` empty = `root`) at most `max_depth` levels down (1 =
    /// directly in `dir`; `None` = the adapter's own bound) that are `wanted`, as `/`-separated
    /// paths relative to `root`, sorted. A missing `dir` has no files. Every entry looked at is
    /// taken from `budget`; when it, or a limit of the walk's own, runs out the walk ends with
    /// what it found and `budget` tells that something was left out.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when `dir` cannot be listed.
    fn list_files(
        &self,
        root: &Path,
        dir: &str,
        max_depth: Option<usize>,
        wanted: &dyn Fn(&str) -> bool,
        budget: &mut ListingBudget,
    ) -> Result<Vec<String>, WorkflowError>;

    /// Whether some folder directly in `root/dir` (not through symlinks, never `.git`) holds a
    /// file named one of `names` directly inside. Lists `dir` once and looks only at those paths,
    /// stopping at the first found, so it stays cheap with thousands of folders. A missing `dir`
    /// holds none.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when `dir` cannot be listed.
    fn any_folder_holds(
        &self,
        root: &Path,
        dir: &str,
        names: &[&str],
    ) -> Result<bool, WorkflowError>;

    /// The folders directly in `root/dir` (not through symlinks, never `.git`), each with the
    /// latest modification of the folder and the files directly in it, sorted by name. A missing
    /// `dir` has none.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when `dir` cannot be listed.
    fn list_folders(&self, root: &Path, dir: &str) -> Result<Vec<FeatureFolder>, WorkflowError>;

    /// The folder `name` directly in `root/dir` (not a symlink), with the latest modification
    /// of the folder and the files directly in it, as `list_folders` gives it, without listing
    /// `dir`; `None` when there is no such folder.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when the folder cannot be read.
    fn find_folder(
        &self,
        root: &Path,
        dir: &str,
        name: &str,
    ) -> Result<Option<FeatureFolder>, WorkflowError>;
}
