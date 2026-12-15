//! Changes module (TECHNICAL.md §3.5 Changes, R15): what changed in a git working directory and
//! across the worktrees of its repository, and the two sides of each file diff.
//!
//! - **Uncommitted**: the working tree vs `HEAD`, untracked files included (ignored ones not).
//!   **On the branch**: `HEAD` vs its merge-base with the base branch (`main` by default, looked
//!   up locally then on `origin`; chosen per repository with `SetBaseBranch`, in memory for now).
//! - **Overview**: every worktree of the repo with its changes; a file changed in two or more
//!   worktrees is **at risk** (a merge conflict in the making).
//! - **Compare**: two worktrees, committed (`git diff <left head> <right head>`) and on disk.
//! - **As pushed** (`ListPushedChanges`): what a pushed branch changes against its base, from the
//!   remote-tracking refs of `origin` (a pull request's files), and how far the local branch is from
//!   it. Never the working tree; nothing is fetched.
//! - **File sides**: a file at a revision (`ls-tree` + `cat-file`) or on disk, never outside the
//!   worktree; binary and oversized files come back without content.
//! - Everything goes through the `Git` port, implemented over the `git` CLI with
//!   machine-readable output (`-z`, `--porcelain=v2`), `GIT_OPTIONAL_LOCKS=0` (the app never
//!   takes the locks the agents' own git commands need), no external diff or textconv drivers,
//!   and a timeout per call that kills its process group. The repository's hooks never run on a
//!   read; the filter drivers of its own config and the fetch of a partial clone's missing
//!   objects, only in a folder the user trusts (`shared::TrustedRoots`, required by `wiring`):
//!   the one opened, which may be inside the worktree git runs at (`OpenedWorktree`).
//! - **File status** (`ReadWorktreeFileStatus`): every file of a worktree that is not clean
//!   (`git status --porcelain=v2`: added, modified, deleted, renamed, untracked, conflicted,
//!   staged or not), capped at 5000 with a `truncated` flag, for the file tree's colors; and
//!   **line changes** (`ReadFileLineChanges`): a file's zero-context hunks vs `HEAD` for the
//!   editor gutter (untracked = all added). Both refresh on `ChangesUpdated`.
//! - Handlers are synchronous and blocking: Tauri commands run them on a blocking thread.
//! - `ChangesUpdated` is published on demand (`RefreshChanges`, `SetBaseBranch`) and by itself
//!   for the worktrees shown (`FollowChanges`, which `list_changes` dispatches; the 8 shown
//!   most recently): a change of their index, `HEAD`, the repository's refs or their files
//!   (`FilesChanged` → `NoteWorkingTreeChange`), debounced (300 ms) and logged at INFO with why.
//!
//! Contract: the event, the port, the commands/queries, the domain model and types the port and
//! event name, the Tauri commands and `wiring` (which, with the `test-support` feature, from
//! `[dev-dependencies]` only, also hands out fakes of the ports: `FakeGit`, `FakeGitStateWatcher`).
//! `NoteWorkingTreeChangeCommand` (the `FilesChanged` handler's) is exported only with the
//! `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::follow_changes_command::FollowChangesCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::note_working_tree_change_command::NoteWorkingTreeChangeCommand;
pub use application::commands::refresh_changes_command::RefreshChangesCommand;
pub use application::commands::set_base_branch_command::SetBaseBranchCommand;
pub use application::commands::unfollow_all_changes_command::UnfollowAllChangesCommand;
pub use application::ports::git::Git;
pub use application::ports::git_state_listener::GitStateListener;
pub use application::ports::git_state_watcher::GitStateWatcher;
pub use application::queries::compare_worktrees_query::CompareWorktreesQuery;
pub use application::queries::list_changes_query::ListChangesQuery;
pub use application::queries::list_pushed_changes_query::ListPushedChangesQuery;
pub use application::queries::list_worktree_changes_query::ListWorktreeChangesQuery;
pub use application::queries::read_file_at_revision_query::ReadFileAtRevisionQuery;
pub use application::queries::read_file_line_changes_query::ReadFileLineChangesQuery;
pub use application::queries::read_worktree_file_status_query::ReadWorktreeFileStatusQuery;
pub use domain::events::changes_updated::ChangesUpdated;
pub use domain::model::commits_apart::CommitsApart;
pub use domain::model::file_change::FileChange;
pub use domain::model::file_status_entry::FileStatusEntry;
pub use domain::model::line_hunk::LineHunk;
pub use domain::model::opened_worktree::OpenedWorktree;
pub use domain::model::repo_path::RepoPath;
pub use domain::model::revision::Revision;
pub use domain::model::worktree::Worktree;
pub use domain::types::change_status::ChangeStatus;
pub use domain::types::changes_error::ChangesError;
pub use domain::types::file_content::FileContent;
pub use domain::types::file_status::FileStatus;
pub use domain::types::git_location::GitLocation;
pub use domain::types::line_counts::LineCounts;
pub use domain::types::refresh_reason::RefreshReason;
pub use presentation::commands::compare_worktrees::compare_worktrees;
pub use presentation::commands::file_line_changes::file_line_changes;
pub use presentation::commands::list_changes::list_changes;
pub use presentation::commands::list_pushed_changes::list_pushed_changes;
pub use presentation::commands::list_worktree_changes::list_worktree_changes;
pub use presentation::commands::read_file_at_revision::read_file_at_revision;
pub use presentation::commands::refresh_changes::refresh_changes;
pub use presentation::commands::set_base_branch::set_base_branch;
pub use presentation::commands::worktree_file_status::worktree_file_status;
