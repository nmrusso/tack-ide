use std::collections::BTreeSet;
use std::path::Path;

use crate::application::ports::artifact_files::ArtifactFiles;
use crate::domain::model::artifact_glob::ArtifactGlob;
use crate::domain::model::listing_budget::ListingBudget;
use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::model::task_list::TaskList;
use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::types::artifact_limits::MAX_FILE_BYTES;
use crate::domain::types::workflow_error::WorkflowError;

/// What reading a task list gave.
pub(crate) enum TaskListRead {
    Missing,
    Read(TaskList),
    /// It could not be read (noted for the summary in the log).
    Failed,
    /// Not read: the answer's budget ran out.
    LeftOut,
}

/// The reads one answer needs (a listing, the plans index, several task lists): all of them share
/// one budget, and what could not be read is logged once, when it ends (`finish`), however many
/// files and artifacts it is.
pub(crate) struct ArtifactScan<'a> {
    files: &'a dyn ArtifactFiles,
    root: &'a Path,
    budget: ListingBudget,
    failures: usize,
    /// What failed first and why.
    first_failure: Option<(String, String)>,
}

impl<'a> ArtifactScan<'a> {
    /// A scan for an answer about `root` (the plans index reads its other working trees too).
    pub(crate) fn new(files: &'a dyn ArtifactFiles, root: &'a Path) -> Self {
        Self {
            files,
            root,
            budget: ListingBudget::default(),
            failures: 0,
            first_failure: None,
        }
    }

    pub(crate) fn budget(&mut self) -> &mut ListingBudget {
        &mut self.budget
    }

    /// The `wanted` files under `root/dir` at most `max_depth` deep, sorted; none when they cannot
    /// be listed.
    pub(crate) fn list(
        &mut self,
        root: &Path,
        dir: &str,
        max_depth: Option<usize>,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Vec<String> {
        self.files
            .list_files(root, dir, max_depth, wanted, &mut self.budget)
            .unwrap_or_else(|error| {
                self.failed(dir, &error);
                Vec::new()
            })
    }

    /// The files `glob` matches, minus those in `claimed`, sorted; as many as the answer has room
    /// for.
    pub(crate) fn matches(
        &mut self,
        glob: &ArtifactGlob,
        claimed: &BTreeSet<String>,
    ) -> Vec<RelativeArtifactPath> {
        if !self.budget.has_room_for_files() {
            return Vec::new();
        }
        let wanted = |path: &str| glob.is_match(path) && !claimed.contains(path);
        self.list(
            self.root,
            &glob.base_dir(),
            glob.depth_below_base(),
            &wanted,
        )
        .iter()
        .filter_map(|path| RelativeArtifactPath::new(path).ok())
        .take_while(|path| self.budget.keep_file(path.as_str()))
        .collect()
    }

    /// Whether the file is there, without reading it. One that cannot be told is listed as there.
    pub(crate) fn exists(&mut self, path: &RelativeArtifactPath) -> bool {
        self.files
            .file_exists(self.root, path)
            .unwrap_or_else(|error| {
                self.failed(path.as_str(), &error);
                true
            })
    }

    /// The task list in the file at `path` of the working tree `root`.
    pub(crate) fn task_list(
        &mut self,
        root: &Path,
        path: &RelativeArtifactPath,
        syntax: &TaskSyntax,
    ) -> TaskListRead {
        if !self.budget.may_read() {
            return TaskListRead::LeftOut;
        }
        match self.files.read_text(root, path) {
            Ok(Some(text)) => {
                self.budget.spend_read(text.len() as u64);
                TaskListRead::Read(TaskList::parse(&text, syntax))
            }
            Ok(None) => TaskListRead::Missing,
            Err(error) => {
                if let WorkflowError::TooLarge { bytes, .. } = &error {
                    // Read up to the limit to find out.
                    self.budget.spend_read((*bytes).min(MAX_FILE_BYTES));
                }
                self.failed(path.as_str(), &error);
                TaskListRead::Failed
            }
        }
    }

    /// `what` (a file, a folder, an artifact) could not be read.
    pub(crate) fn failed(&mut self, what: &str, error: &WorkflowError) {
        self.failures += 1;
        self.first_failure
            .get_or_insert_with(|| (what.to_owned(), shared::error_chain(error)));
    }

    /// Logs what could not be read, in one line. Whether something was left out of the answer.
    pub(crate) fn finish(self) -> bool {
        if let Some((first, error)) = &self.first_failure {
            tracing::warn!(
                root = %self.root.display(),
                count = self.failures,
                first,
                error,
                "some workflow artifacts could not be read"
            );
        }
        self.budget.is_cut()
    }
}
