use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use shared::TrustedRoots;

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
use crate::infrastructure::mappers::diff_output::{fields, file_changes};
use crate::infrastructure::mappers::ls_tree_entry::LsTreeEntry;
use crate::infrastructure::mappers::porcelain_status_entries::file_status_entries;
use crate::infrastructure::mappers::status_output::StatusOutput;
use crate::infrastructure::mappers::worktree_list_output::worktrees;
use crate::infrastructure::mappers::zero_context_hunks::zero_context_hunks;
use crate::infrastructure::services::git_cli::{GitCli, canonical, failed, subcommand};
use crate::infrastructure::services::git_reads::{GitReads, lacks_an_object};
use crate::infrastructure::services::working_tree_files::{
    WorkingTreeBytes as Bytes, WorkingTreeFiles,
};

/// The options of every `diff`: no external diff drivers or text conversion (they run user
/// commands), a submodule as its two commits (`diff.submodule` may ask for a diff of its files,
/// made by another git without these options).
const DIFF_OPTIONS: [&str; 3] = ["--no-ext-diff", "--no-textconv", "--submodule=short"];

/// `Git` over the `git` CLI (`status --porcelain=v2`, `diff --name-status/--numstat`, `diff -U0`,
/// `merge-base`, `ls-tree` + `cat-file`, `worktree list --porcelain`, `worktree add`) and the files
/// on disk.
pub(crate) struct CliGit {
    git: GitCli,
    files: WorkingTreeFiles,
}

impl CliGit {
    /// `program` is the git executable (`git` on `PATH`); each call is killed past `timeout`.
    /// What a repository names runs as `GitReads` says, by whether `trusted` trusts the folder
    /// that was opened.
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        timeout: Duration,
        trusted: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self {
            git: GitCli::new(program, timeout, trusted),
            files: WorkingTreeFiles,
        }
    }

    /// A one-line answer (`rev-parse`, `merge-base`) when git exits 0, `None` when it exits 1
    /// (or with any other code when `missing_is_any_failure`).
    fn single_line(
        git: &GitReads<'_>,
        root: &Path,
        args: &[&str],
        missing_is_any_failure: bool,
    ) -> Result<Option<String>, ChangesError> {
        let output = git.run(root, args)?;
        if output.status.success() {
            let line = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            return Ok((!line.is_empty()).then_some(line));
        }
        if output.exited_with(1) || missing_is_any_failure {
            return Ok(None);
        }
        Err(git.failure(&subcommand(args), &output))
    }

    /// `git diff <args> --name-status` and `--numstat`, renames detected, joined.
    fn diff(
        git: &GitReads<'_>,
        root: &Path,
        args: &[&str],
    ) -> Result<Vec<FileChange>, ChangesError> {
        let run = |format: &str| {
            let mut all = git.comparing("diff", &DIFF_OPTIONS);
            all.extend(["-M", format, "-z"]);
            all.extend(args);
            git.run_ok(root, &all)
        };
        file_changes(&run("--name-status")?, &run("--numstat")?)
    }

    /// The folder of the main worktree `listed` by `git worktree list` run in `root`. Git lists a
    /// submodule's by its git dir (`.git/modules/<name>` of the outer repository), where nothing
    /// can be read: its checkout is the one that git dir names. `listed` as is otherwise.
    fn main_checkout(&self, root: &Path, listed: PathBuf) -> Result<PathBuf, ChangesError> {
        if listed.join(".git").exists() || self.locate(root)?.repository != listed {
            return Ok(listed);
        }
        let mut git_dir = OsString::from("--git-dir=");
        git_dir.push(&listed);
        let args = [git_dir, "rev-parse".into(), "--show-toplevel".into()];
        let output = self.git.names().run(&listed, &args)?;
        let checkout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        Ok(if output.status.success() && !checkout.is_empty() {
            canonical(Path::new(&checkout))
        } else {
            listed
        })
    }

    /// The id of the empty tree in this repository's hash format (diffing against it before the
    /// first commit lists every file as added).
    fn empty_tree(git: &GitReads<'_>, root: &Path) -> Result<String, ChangesError> {
        let output = git.run_ok(root, &["hash-object", "-t", "tree", "/dev/null"])?;
        Ok(String::from_utf8_lossy(&output).trim().to_owned())
    }

    fn untracked_change(&self, root: &Path, path: RepoPath) -> FileChange {
        let lines = match self.files.read(root, &path) {
            Ok(FileContent::Text(text)) => Some(LineCounts::of_added_text(&text)),
            _ => None,
        };
        FileChange::new(ChangeStatus::Added, path, None, lines)
    }

    /// `+n −m` between two files on disk (`git diff --no-index`, which exits 1 when they
    /// differ), run in the worktree at `root`: its attributes and drivers apply.
    fn numstat_between(
        git: &GitReads<'_>,
        root: &Path,
        left: &Path,
        right: &Path,
    ) -> Result<Option<LineCounts>, ChangesError> {
        let mut args: Vec<OsString> = ["diff", "--no-index", "--no-ext-diff", "--no-textconv"]
            .into_iter()
            .chain(["--numstat", "-z", "--"])
            .map(OsString::from)
            .collect();
        args.extend([left.as_os_str().to_owned(), right.as_os_str().to_owned()]);
        let output = git.run(root, &args)?;
        if !output.status.success() && !output.exited_with(1) {
            return Err(git.failure("diff", &output));
        }
        let record = fields(&output.stdout).next().unwrap_or_default();
        let mut parts = record.split('\t');
        Ok(
            match (
                parts.next().and_then(|n| n.parse().ok()),
                parts.next().and_then(|n| n.parse().ok()),
            ) {
                (Some(added), Some(removed)) => Some(LineCounts::new(added, removed)),
                _ => None,
            },
        )
    }
}

impl Git for CliGit {
    fn locate(&self, directory: &Path) -> Result<GitLocation, ChangesError> {
        match fs::metadata(directory) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => {
                return Err(ChangesError::DirectoryNotFound(
                    directory.display().to_string(),
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(ChangesError::DirectoryNotFound(
                    directory.display().to_string(),
                ));
            }
            Err(error) => {
                return Err(ChangesError::Inaccessible {
                    path: directory.display().to_string(),
                    reason: error.to_string(),
                });
            }
        }
        let output = self.git.names().run(
            directory,
            &[
                "rev-parse",
                "--path-format=absolute",
                "--show-toplevel",
                "--git-common-dir",
            ],
        )?;
        if !output.status.success() {
            tracing::debug!(directory = %directory.display(), stderr = %output.stderr_text(), "not a git worktree");
            return Err(ChangesError::NotAGitRepository(
                directory.display().to_string(),
            ));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let mut lines = text.lines();
        let (Some(root), Some(repository)) = (lines.next(), lines.next()) else {
            return Err(failed("rev-parse", "unexpected output"));
        };
        Ok(GitLocation {
            root: canonical(Path::new(root)),
            repository: canonical(Path::new(repository)),
        })
    }

    fn current_branch(&self, root: &Path) -> Result<Option<String>, ChangesError> {
        Self::single_line(
            &self.git.names(),
            root,
            &["symbolic-ref", "-q", "--short", "HEAD"],
            false,
        )
    }

    fn default_branch(&self, root: &Path) -> Result<Option<String>, ChangesError> {
        let git = self.git.names();
        let origin_head = Self::single_line(
            &git,
            root,
            &["symbolic-ref", "-q", "--short", "refs/remotes/origin/HEAD"],
            true,
        )?;
        if let Some(branch) = origin_head
            .as_deref()
            .and_then(|head| head.strip_prefix("origin/"))
        {
            return Ok(Some(branch.to_owned()));
        }
        for branch in ["main", "master"] {
            let local = format!("refs/heads/{branch}");
            if Self::single_line(&git, root, &["rev-parse", "-q", "--verify", &local], true)?
                .is_some()
            {
                return Ok(Some(branch.to_owned()));
            }
        }
        Ok(None)
    }

    fn resolve_commit(
        &self,
        worktree: &OpenedWorktree,
        revision: &Revision,
    ) -> Result<Option<String>, ChangesError> {
        let commit = format!("{revision}^{{commit}}");
        Self::single_line(
            &self.git.commits(worktree),
            worktree.root(),
            &["rev-parse", "-q", "--verify", &commit],
            true,
        )
    }

    fn merge_base(
        &self,
        worktree: &OpenedWorktree,
        a: &str,
        b: &str,
    ) -> Result<Option<String>, ChangesError> {
        Self::single_line(
            &self.git.commits(worktree),
            worktree.root(),
            &["merge-base", "--end-of-options", a, b],
            false,
        )
    }

    fn commits_apart(
        &self,
        worktree: &OpenedWorktree,
        left: &str,
        right: &str,
    ) -> Result<CommitsApart, ChangesError> {
        let range = format!("{left}...{right}");
        let args = [
            "rev-list",
            "--count",
            "--left-right",
            "--end-of-options",
            &range,
        ];
        let output = self.git.commits(worktree).run_ok(worktree.root(), &args)?;
        let text = String::from_utf8_lossy(&output);
        let mut counts = text.split_whitespace().map(str::parse);
        match (counts.next(), counts.next()) {
            (Some(Ok(only_left)), Some(Ok(only_right))) => Ok(CommitsApart {
                only_left,
                only_right,
            }),
            _ => Err(failed("rev-list", "unexpected output")),
        }
    }

    fn uncommitted_changes(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileChange>, ChangesError> {
        let git = self.git.contents(worktree)?;
        let root = worktree.root();
        let status = git.comparing(
            "status",
            &[
                "--porcelain=v2",
                "-z",
                "--branch",
                "--untracked-files=all",
                "--no-renames",
            ],
        );
        let status = StatusOutput::parse(&git.run_ok(root, &status)?)?;
        let against = if status.unborn {
            Self::empty_tree(&git, root)?
        } else {
            "HEAD".to_owned()
        };
        let mut changes = Self::diff(&git, root, &["--end-of-options", &against, "--"])?;
        changes.extend(
            status
                .untracked
                .into_iter()
                .map(|path| self.untracked_change(root, path)),
        );
        changes.sort_by(|a, b| a.path().cmp(b.path()));
        Ok(changes)
    }

    fn file_statuses(
        &self,
        worktree: &OpenedWorktree,
    ) -> Result<Vec<FileStatusEntry>, ChangesError> {
        let git = self.git.contents(worktree)?;
        let status = git.comparing(
            "status",
            &["--porcelain=v2", "-z", "--untracked-files=all", "--renames"],
        );
        file_status_entries(&git.run_ok(worktree.root(), &status)?)
    }

    fn line_changes(
        &self,
        worktree: &OpenedWorktree,
        path: &RepoPath,
    ) -> Result<Vec<LineHunk>, ChangesError> {
        let git = self.git.contents(worktree)?;
        let root = worktree.root();
        let head = Self::single_line(
            &git,
            root,
            &["rev-parse", "-q", "--verify", "HEAD^{commit}"],
            true,
        )?;
        let against = match head {
            Some(commit) => commit,
            None => Self::empty_tree(&git, root)?,
        };
        let mut args = git.comparing("diff", &DIFF_OPTIONS);
        args.extend([
            "--no-color",
            "-U0",
            "--end-of-options",
            &against,
            "--",
            path.as_str(),
        ]);
        let diff = git.run_ok(root, &args)?;
        if !diff.is_empty() {
            // Tracked and changed: its hunks (none for a binary file or a mode change).
            return Ok(zero_context_hunks(&diff));
        }
        let untracked = git.run_ok(
            root,
            &[
                "ls-files",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                path.as_str(),
            ],
        )?;
        if !fields(&untracked).any(|listed| listed == path.as_str()) {
            return Ok(Vec::new());
        }
        Ok(match self.files.read(root, path)? {
            FileContent::Text(text) => LineHunk::whole_file(LineCounts::of_added_text(&text).added)
                .into_iter()
                .collect(),
            _ => Vec::new(),
        })
    }

    fn committed_changes(
        &self,
        worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError> {
        let git = self.git.contents(worktree)?;
        Self::diff(&git, worktree.root(), &["--end-of-options", from, to, "--"])
    }

    fn committed_changes_here(
        &self,
        worktree: &OpenedWorktree,
        from: &str,
        to: &str,
    ) -> Result<Vec<FileChange>, ChangesError> {
        let git = self.git.contents(worktree)?.without_fetching();
        let root = worktree.root();
        let range = ["--end-of-options", from, to, "--"];
        match Self::diff(&git, root, &range) {
            // Which files differ is in the trees; their content is only for the rest.
            Err(error) if lacks_an_object(&error) => {
                let mut args = git.comparing("diff", &DIFF_OPTIONS);
                args.extend(["--no-renames", "--name-status", "-z"]);
                args.extend(range);
                file_changes(&git.run_ok(root, &args)?, &[])
            }
            changes => changes,
        }
    }

    fn file_at_commit(
        &self,
        worktree: &OpenedWorktree,
        commit: &str,
        path: &RepoPath,
    ) -> Result<FileContent, ChangesError> {
        let git = self.git.objects(worktree);
        let root = worktree.root();
        let listing = git.run_ok(
            root,
            &[
                "ls-tree",
                "-z",
                "--long",
                "--end-of-options",
                commit,
                "--",
                path.as_str(),
            ],
        )?;
        let Some(entry) = LsTreeEntry::parse_all(&listing)
            .into_iter()
            .find(|entry| entry.path == path.as_str())
        else {
            return Ok(FileContent::Missing);
        };
        if entry.is_submodule() {
            // What `git diff` shows for a submodule.
            return Ok(FileContent::Text(format!(
                "Subproject commit {}\n",
                entry.object
            )));
        }
        if !entry.is_blob() {
            return Ok(FileContent::Missing);
        }
        if let Some(size) = entry
            .size
            .filter(|size| *size > FileContent::MAX_TEXT_BYTES)
        {
            return Ok(FileContent::TooLarge { size });
        }
        let bytes = git.run_ok(root, &["cat-file", "blob", &entry.object])?;
        Ok(FileContent::from_bytes(&bytes))
    }

    fn working_tree_file(&self, root: &Path, path: &RepoPath) -> Result<FileContent, ChangesError> {
        self.files.read(root, path)
    }

    fn worktrees(&self, root: &Path) -> Result<Vec<Worktree>, ChangesError> {
        let output = self
            .git
            .names()
            .run_ok(root, &["worktree", "list", "--porcelain", "-z"])?;
        worktrees(&output)
            .into_iter()
            .map(|worktree| {
                let listed = canonical(&worktree.root);
                let root = if worktree.main && !worktree.bare {
                    self.main_checkout(root, listed)?
                } else {
                    listed
                };
                Ok(Worktree { root, ..worktree })
            })
            .collect()
    }

    fn add_worktree(&self, root: &Path, path: &Path, branch: &str) -> Result<(), ChangesError> {
        let args: Vec<OsString> = vec![
            "worktree".into(),
            "add".into(),
            "--quiet".into(),
            "-b".into(),
            branch.into(),
            "--".into(),
            path.as_os_str().to_owned(),
        ];
        self.git.write(root, &args).map(|_| ())
    }

    fn compare_working_trees(
        &self,
        left: &OpenedWorktree,
        right: &Path,
        paths: &[RepoPath],
    ) -> Result<Vec<FileChange>, ChangesError> {
        let git = self.git.contents(left)?;
        let left = left.root();
        let mut changes = Vec::new();
        for path in paths {
            let before = self.files.bytes(left, path)?;
            let after = self.files.bytes(right, path)?;
            let (status, lines) = match (&before, &after) {
                (Bytes::Missing, Bytes::Missing) => continue,
                (Bytes::Missing, after) => (ChangeStatus::Added, added_lines(after)),
                (before, Bytes::Missing) => (
                    ChangeStatus::Deleted,
                    added_lines(before).map(|lines| LineCounts::new(0, lines.added)),
                ),
                (Bytes::TooLarge { .. }, _) | (_, Bytes::TooLarge { .. }) => {
                    (ChangeStatus::Modified, None)
                }
                (Bytes::Read(before), Bytes::Read(after)) if before == after => continue,
                (Bytes::Read(_), Bytes::Read(_)) => {
                    let (Some(left_file), Some(right_file)) = (
                        self.files.resolve(left, path)?,
                        self.files.resolve(right, path)?,
                    ) else {
                        continue;
                    };
                    (
                        ChangeStatus::Modified,
                        Self::numstat_between(&git, left, &left_file, &right_file)?,
                    )
                }
            };
            changes.push(FileChange::new(status, path.clone(), None, lines));
        }
        Ok(changes)
    }
}

/// The lines of a whole file, or `None` when it is binary, too large or not there.
fn added_lines(file: &Bytes) -> Option<LineCounts> {
    let Bytes::Read(bytes) = file else {
        return None;
    };
    FileContent::from_bytes(bytes)
        .text()
        .map(LineCounts::of_added_text)
}
