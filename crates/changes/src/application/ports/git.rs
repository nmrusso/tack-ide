use std::path::Path;

use crate::domain::model::commits_apart::CommitsApart;
use crate::domain::model::file_change::FileChange;
use crate::domain::model::file_status_entry::FileStatusEntry;
use crate::domain::model::line_hunk::LineHunk;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::model::revision::Revision;
use crate::domain::model::worktree::Worktree;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::file_content::FileContent;
use crate::domain::types::git_location::GitLocation;

/// Port: the app's one git port — what git (and the files in a worktree) say about changes and
/// worktrees, and the one call that changes a repository (`add_worktree`). Every call is
/// blocking. Other modules use it through this contract (the Project module lists a project's
/// worktrees and creates new ones; the Workflows and Session modules read worktrees and
/// branches).
///
/// `root` is always the root of a worktree, as `locate` returned it; paths are relative to it. What
/// reads commits or the content of files takes an `OpenedWorktree` instead: what the repository
/// names only runs when the folder that was opened is trusted.
pub trait Git: Send + Sync {
    /// The worktree `directory` is in and its repository.
    ///
    /// # Errors
    ///
    /// `DirectoryNotFound` when the folder does not exist, `NotAGitRepository` when it is not
    /// inside a git worktree.
    fn locate(&self, directory: &Path) -> Result<GitLocation, ChangesError>;

    /// The branch checked out at `root`; `None` when `HEAD` is detached.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn current_branch(&self, root: &Path) -> Result<Option<String>, ChangesError>;

    /// The repository's default branch: the one `origin/HEAD` points to, else a local `main`,
    /// else a local `master`; `None` when none of them exists.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn default_branch(&self, root: &Path) -> Result<Option<String>, ChangesError>;

    /// The commit id `revision` names; `None` when it names none (a missing branch, an unborn
    /// `HEAD`).
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn resolve_commit(
        &self,
        worktree: &OpenedWorktree,
        revision: &Revision,
    ) -> Result<Option<String>, ChangesError>;

    /// The best common ancestor of two commits; `None` when they share no history.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn merge_base(
        &self,
        worktree: &OpenedWorktree,
        a: &str,
        b: &str,
    ) -> Result<Option<String>, ChangesError>;

    /// How many commits `left` has that `right` lacks, and the other way round.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn commits_apart(
        &self,
        worktree: &OpenedWorktree,
        left: &str,
        right: &str,
    ) -> Result<CommitsApart, ChangesError>;

    /// The working tree vs `HEAD` (vs nothing before the first commit), untracked files included
    /// as added, ignored files left out.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn uncommitted_changes(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileChange>, ChangesError>;

    /// Every file of `worktree` that is not clean (`git status`): added, modified,
    /// deleted, renamed (in the index), untracked or conflicted, each saying whether some of it is
    /// staged. Ignored files are left out; so is `.git`.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn file_statuses(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileStatusEntry>, ChangesError>;

    /// The lines of `path` on disk in `worktree` that differ from `HEAD` (from
    /// nothing before the first commit), as zero-context hunks. An untracked file is all added;
    /// a clean, ignored, binary or missing file has none.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn line_changes(
        &self,
        worktree: &OpenedWorktree,
        path: &RepoPath,
    ) -> Result<Vec<LineHunk>, ChangesError>;

    /// What changed from commit `from` to commit `to`, renames detected.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn committed_changes(
        &self,
        worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError>;

    /// [`committed_changes`](Self::committed_changes) from what is here, whatever the user trusts:
    /// nothing is fetched. When a file's content is not here (a partial clone), they are listed
    /// without line counts, a rename as a deletion and an addition.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn committed_changes_here(
        &self,
        worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError>;

    /// The content of `path` in `commit`; `Missing` when the commit has no such file.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn file_at_commit(
        &self,
        worktree: &OpenedWorktree,
        commit: &str,
        path: &RepoPath,
    ) -> Result<FileContent, ChangesError>;

    /// The content of `path` on disk in the worktree at `root`; `Missing` when there is none.
    ///
    /// # Errors
    ///
    /// `PathOutsideWorktree` when `path` resolves (through a symlink) outside `root`; a
    /// `ChangesError` when it cannot be read.
    fn working_tree_file(&self, root: &Path, path: &RepoPath) -> Result<FileContent, ChangesError>;

    /// Every worktree of the repository `root` belongs to, the main one first.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when git cannot run or fails.
    fn worktrees(&self, root: &Path) -> Result<Vec<Worktree>, ChangesError>;

    /// Creates a linked worktree at `path` (absolute; missing parent folders are created) on a new
    /// branch `branch` started from `root`'s `HEAD`.
    ///
    /// # Errors
    ///
    /// `GitFailed` when git refuses (the branch exists, `path` is not empty).
    fn add_worktree(&self, root: &Path, path: &Path, branch: &str) -> Result<(), ChangesError>;

    /// `paths` compared on disk from the worktree at `left` to the one at `right`: added (only on
    /// the right), deleted (only on the left) or modified. Equal files are left out. A file over
    /// `FileContent::MAX_TEXT_BYTES` on either side is not read: it is listed without line counts,
    /// as modified when both have it.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when a file cannot be read or compared.
    fn compare_working_trees(
        &self,
        left: &OpenedWorktree,
        right: &Path,
        paths: &[RepoPath],
    ) -> Result<Vec<FileChange>, ChangesError>;
}
