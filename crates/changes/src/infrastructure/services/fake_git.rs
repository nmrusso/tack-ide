//! A `Git` made of what the test told it, for the tests of this module and of the modules that
//! use its contract (feature `test-support`, never in the app).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};

use shared::MutexExt;

use crate::application::ports::git::Git;
use crate::domain::model::commits_apart::CommitsApart;
use crate::domain::model::file_change::FileChange;
use crate::domain::model::file_status_entry::FileStatusEntry;
use crate::domain::model::line_hunk::LineHunk;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::model::revision::Revision;
use crate::domain::model::worktree::Worktree;
use crate::domain::types::change_status::ChangeStatus;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::file_content::FileContent;
use crate::domain::types::git_location::GitLocation;
use crate::domain::types::line_counts::LineCounts;
use crate::infrastructure::services::locate_hold::LocateHold;

/// A git made of what it was told: locations, refs, diffs, files and worktrees. Asked about
/// anything it was not told, it answers "nothing" (no commit, no change, a missing file); no
/// default branch until `default_branch_is`.
#[derive(Default)]
pub struct FakeGit {
    locations: Mutex<HashMap<PathBuf, GitLocation>>,
    /// Revision text → commit, per worktree root.
    commits: Mutex<HashMap<(PathBuf, String), String>>,
    branches: Mutex<HashMap<PathBuf, String>>,
    /// Worktree folders that are gone (`remove_worktree`).
    removed: Mutex<HashSet<PathBuf>>,
    default_branch: Mutex<Option<String>>,
    merge_bases: Mutex<HashMap<(String, String), String>>,
    apart: Mutex<HashMap<(String, String), CommitsApart>>,
    uncommitted: Mutex<HashMap<PathBuf, Vec<FileChange>>>,
    committed: Mutex<HashMap<(String, String), Vec<FileChange>>>,
    /// (commit, path) → content.
    blobs: Mutex<HashMap<(String, String), FileContent>>,
    /// (worktree root, path) → content on disk.
    disk: Mutex<HashMap<(PathBuf, String), String>>,
    worktree_list: Mutex<Vec<Worktree>>,
    /// Files that are not clean, per worktree root.
    statuses: Mutex<HashMap<PathBuf, Vec<FileStatusEntry>>>,
    /// (worktree root, path) → hunks vs `HEAD`.
    hunks: Mutex<HashMap<(PathBuf, String), Vec<LineHunk>>>,
    /// Directories whose next `locate` waits (`hold_locate`).
    held: Mutex<HashMap<PathBuf, HeldLocate>>,
    locate_calls: AtomicUsize,
}

/// The fake's side of a held `locate`: it signals `entered`, then waits on `release`.
struct HeldLocate {
    entered: mpsc::Sender<()>,
    release: Receiver<()>,
}

impl FakeGit {
    /// The repository `worktree` puts its worktrees in.
    pub const REPO: &str = "/work/app/.git";

    /// The next `locate` of `directory` blocks until the returned hold is released.
    pub fn hold_locate(&self, directory: &str) -> LocateHold {
        let (entered_tx, entered) = mpsc::channel();
        let (release, release_rx) = mpsc::channel();
        self.held.lock_unpoisoned().insert(
            PathBuf::from(directory),
            HeldLocate {
                entered: entered_tx,
                release: release_rx,
            },
        );
        LocateHold::new(entered, release)
    }

    /// `directory` is inside the worktree at `root` of the repository `repository`.
    pub fn locate_at(&self, directory: &str, root: &str, repository: &str) {
        self.locations.lock_unpoisoned().insert(
            PathBuf::from(directory),
            GitLocation {
                root: PathBuf::from(root),
                repository: PathBuf::from(repository),
            },
        );
    }

    /// A worktree of `REPO` rooted at `root` on `branch` (`None`: detached) at commit `head`,
    /// located from its root. The first one is the main worktree.
    pub fn worktree(&self, root: &str, branch: Option<&str>, head: Option<&str>) {
        self.locate_at(root, root, Self::REPO);
        self.checkout(root, branch);
        if let Some(head) = head {
            self.commit(root, "HEAD", head);
        }
        let mut worktrees = self.worktree_list.lock_unpoisoned();
        let main = worktrees.is_empty();
        worktrees.push(Worktree {
            root: PathBuf::from(root),
            head: head.map(str::to_owned),
            branch: branch.map(str::to_owned),
            main,
            bare: false,
            locked: false,
            prunable: false,
        });
    }

    /// `worktree` is listed by `worktrees` as is (nothing locates it: its folder may be gone).
    pub fn list_worktree(&self, worktree: Worktree) {
        self.worktree_list.lock_unpoisoned().push(worktree);
    }

    /// The worktree at `root` is now on `branch` (`None`: detached).
    pub fn checkout(&self, root: &str, branch: Option<&str>) {
        let mut branches = self.branches.lock_unpoisoned();
        match branch {
            Some(branch) => branches.insert(PathBuf::from(root), branch.to_owned()),
            None => branches.remove(Path::new(root)),
        };
    }

    /// The folder of the worktree at `root` is gone: nothing in it is located any more, nor its
    /// branch read.
    pub fn remove_worktree(&self, root: &str) {
        self.removed.lock_unpoisoned().insert(PathBuf::from(root));
    }

    /// Fails when `directory` is in a worktree that is gone.
    fn exists(&self, directory: &Path) -> Result<(), ChangesError> {
        let removed = self.removed.lock_unpoisoned();
        if directory.ancestors().any(|folder| removed.contains(folder)) {
            return Err(ChangesError::DirectoryNotFound(
                directory.display().to_string(),
            ));
        }
        Ok(())
    }

    /// The repository's default branch.
    pub fn default_branch_is(&self, branch: &str) {
        *self.default_branch.lock_unpoisoned() = Some(branch.to_owned());
    }

    pub fn commit(&self, root: &str, revision: &str, commit: &str) {
        self.commits.lock_unpoisoned().insert(
            (PathBuf::from(root), revision.to_owned()),
            commit.to_owned(),
        );
    }

    pub fn merge_base(&self, a: &str, b: &str, base: &str) {
        self.merge_bases
            .lock_unpoisoned()
            .insert((a.to_owned(), b.to_owned()), base.to_owned());
    }

    /// `left` and `right` are `apart` (0 and 0 until told).
    pub fn commits_apart(&self, left: &str, right: &str, apart: CommitsApart) {
        self.apart
            .lock_unpoisoned()
            .insert((left.to_owned(), right.to_owned()), apart);
    }

    pub fn uncommitted(&self, root: &str, changes: Vec<FileChange>) {
        self.uncommitted
            .lock_unpoisoned()
            .insert(PathBuf::from(root), changes);
    }

    pub fn committed(&self, from: &str, to: &str, changes: Vec<FileChange>) {
        self.committed
            .lock_unpoisoned()
            .insert((from.to_owned(), to.to_owned()), changes);
    }

    pub fn blob(&self, commit: &str, path: &str, content: FileContent) {
        self.blobs
            .lock_unpoisoned()
            .insert((commit.to_owned(), path.to_owned()), content);
    }

    pub fn statuses(&self, root: &str, entries: Vec<FileStatusEntry>) {
        self.statuses
            .lock_unpoisoned()
            .insert(PathBuf::from(root), entries);
    }

    pub fn hunks(&self, root: &str, path: &str, hunks: Vec<LineHunk>) {
        self.hunks
            .lock_unpoisoned()
            .insert((PathBuf::from(root), path.to_owned()), hunks);
    }

    pub fn on_disk(&self, root: &str, path: &str, text: &str) {
        self.disk
            .lock_unpoisoned()
            .insert((PathBuf::from(root), path.to_owned()), text.to_owned());
    }

    /// How many times `locate` was called.
    pub fn locate_calls(&self) -> usize {
        self.locate_calls.load(Ordering::SeqCst)
    }
}

impl Git for FakeGit {
    fn locate(&self, directory: &Path) -> Result<GitLocation, ChangesError> {
        self.locate_calls.fetch_add(1, Ordering::SeqCst);
        let hold = self.held.lock_unpoisoned().remove(directory);
        if let Some(held) = hold {
            held.entered.send(()).ok();
            held.release.recv().ok();
        }
        self.exists(directory)?;
        self.locations
            .lock_unpoisoned()
            .get(directory)
            .cloned()
            .ok_or_else(|| ChangesError::NotAGitRepository(directory.display().to_string()))
    }

    fn current_branch(&self, root: &Path) -> Result<Option<String>, ChangesError> {
        self.exists(root)?;
        Ok(self.branches.lock_unpoisoned().get(root).cloned())
    }

    fn default_branch(&self, _root: &Path) -> Result<Option<String>, ChangesError> {
        Ok(self.default_branch.lock_unpoisoned().clone())
    }

    fn resolve_commit(
        &self,
        worktree: &OpenedWorktree,
        revision: &Revision,
    ) -> Result<Option<String>, ChangesError> {
        Ok(self
            .commits
            .lock_unpoisoned()
            .get(&(worktree.root().to_path_buf(), revision.as_str().to_owned()))
            .cloned())
    }

    fn merge_base(
        &self,
        _worktree: &OpenedWorktree,
        a: &str,
        b: &str,
    ) -> Result<Option<String>, ChangesError> {
        Ok(self
            .merge_bases
            .lock_unpoisoned()
            .get(&(a.to_owned(), b.to_owned()))
            .cloned())
    }

    fn commits_apart(
        &self,
        _worktree: &OpenedWorktree,
        left: &str,
        right: &str,
    ) -> Result<CommitsApart, ChangesError> {
        Ok(self
            .apart
            .lock_unpoisoned()
            .get(&(left.to_owned(), right.to_owned()))
            .copied()
            .unwrap_or_default())
    }

    fn uncommitted_changes(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileChange>, ChangesError> {
        Ok(self
            .uncommitted
            .lock_unpoisoned()
            .get(worktree.root())
            .cloned()
            .unwrap_or_default())
    }

    fn file_statuses(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileStatusEntry>, ChangesError> {
        Ok(self
            .statuses
            .lock_unpoisoned()
            .get(worktree.root())
            .cloned()
            .unwrap_or_default())
    }

    fn line_changes(
        &self,
        worktree: &OpenedWorktree,
        path: &RepoPath,
    ) -> Result<Vec<LineHunk>, ChangesError> {
        Ok(self
            .hunks
            .lock_unpoisoned()
            .get(&(worktree.root().to_path_buf(), path.as_str().to_owned()))
            .cloned()
            .unwrap_or_default())
    }

    fn committed_changes(
        &self,
        _worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError> {
        Ok(self
            .committed
            .lock_unpoisoned()
            .get(&(from.to_owned(), to.to_owned()))
            .cloned()
            .unwrap_or_default())
    }

    fn committed_changes_here(
        &self,
        worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError> {
        self.committed_changes(worktree, from, to)
    }

    fn file_at_commit(
        &self,
        _worktree: &OpenedWorktree,
        commit: &str,
        path: &RepoPath,
    ) -> Result<FileContent, ChangesError> {
        Ok(self
            .blobs
            .lock_unpoisoned()
            .get(&(commit.to_owned(), path.as_str().to_owned()))
            .cloned()
            .unwrap_or(FileContent::Missing))
    }

    fn working_tree_file(&self, root: &Path, path: &RepoPath) -> Result<FileContent, ChangesError> {
        Ok(self
            .disk
            .lock_unpoisoned()
            .get(&(root.to_path_buf(), path.as_str().to_owned()))
            .map_or(FileContent::Missing, |text| FileContent::Text(text.clone())))
    }

    fn worktrees(&self, _root: &Path) -> Result<Vec<Worktree>, ChangesError> {
        Ok(self.worktree_list.lock_unpoisoned().clone())
    }

    fn add_worktree(&self, _root: &Path, path: &Path, branch: &str) -> Result<(), ChangesError> {
        self.worktree_list.lock_unpoisoned().push(Worktree {
            root: path.to_path_buf(),
            head: None,
            branch: Some(branch.to_owned()),
            main: false,
            bare: false,
            locked: false,
            prunable: false,
        });
        Ok(())
    }

    /// Compares the fake disk contents; counts are whole-file line counts.
    fn compare_working_trees(
        &self,
        left: &OpenedWorktree,
        right: &Path,
        paths: &[RepoPath],
    ) -> Result<Vec<FileChange>, ChangesError> {
        let disk = self.disk.lock_unpoisoned();
        let mut changes = Vec::new();
        for path in paths {
            let before = disk.get(&(left.root().to_path_buf(), path.as_str().to_owned()));
            let after = disk.get(&(right.to_path_buf(), path.as_str().to_owned()));
            let (status, lines) = match (before, after) {
                (None, None) => continue,
                (Some(before), Some(after)) if before == after => continue,
                (None, Some(after)) => (ChangeStatus::Added, LineCounts::of_added_text(after)),
                (Some(before), None) => {
                    (ChangeStatus::Deleted, LineCounts::of_removed_text(before))
                }
                (Some(_), Some(_)) => (ChangeStatus::Modified, LineCounts::new(1, 1)),
            };
            changes.push(FileChange::new(status, path.clone(), None, Some(lines)));
        }
        Ok(changes)
    }
}
