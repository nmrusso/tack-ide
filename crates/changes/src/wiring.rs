//! Builds the Changes module: the `Git` port over the git CLI, the git state watcher (`notify`),
//! the in-memory base branches and every handler. The composition root manages
//! `ChangesHandlers` as Tauri state, registers `ui_events()`, calls `forward_events_to_ui` and
//! `start_event_handlers` (the Files module's `FilesChanged`) once the app is set up, and
//! `release_page` / `shutdown` when a page (re)loads and on exit. `ChangesUpdated` is
//! published on the module's own bus; other modules subscribe to `updated()`.
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), it also
//! hands out fakes of the ports for `ChangesHandlers::build` and for the modules that use this
//! module's contract (`FakeGit`, `FakeGitStateWatcher`), and a git state watcher with short
//! debounce windows (`debounced_git_state_watcher`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use files::FilesChanged;
use shared::{
    BroadcastEventBus, DebounceWindows, EventBus, KnownRoots, RootAllowList, SharedError,
    TrustedRoots,
};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unfollow_all_changes_command::UnfollowAllChangesCommand;
use crate::application::handlers::compare_worktrees_handler::CompareWorktreesHandler;
use crate::application::handlers::follow_changes_handler::FollowChangesHandler;
use crate::application::handlers::list_changes_handler::ListChangesHandler;
use crate::application::handlers::list_pushed_changes_handler::ListPushedChangesHandler;
use crate::application::handlers::list_worktree_changes_handler::ListWorktreeChangesHandler;
use crate::application::handlers::note_working_tree_change_handler::NoteWorkingTreeChangeHandler;
use crate::application::handlers::read_file_at_revision_handler::ReadFileAtRevisionHandler;
use crate::application::handlers::read_file_line_changes_handler::ReadFileLineChangesHandler;
use crate::application::handlers::read_worktree_file_status_handler::ReadWorktreeFileStatusHandler;
use crate::application::handlers::refresh_changes_handler::RefreshChangesHandler;
use crate::application::handlers::set_base_branch_handler::SetBaseBranchHandler;
use crate::application::handlers::unfollow_all_changes_handler::UnfollowAllChangesHandler;
use crate::application::ports::git::Git;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::application::services::change_set_reader::ChangeSetReader;
use crate::application::services::changes_announcer::ChangesAnnouncer;
use crate::domain::events::changes_updated::ChangesUpdated;
use crate::domain::model::followed_worktrees::FollowedWorktrees;
use crate::infrastructure::repositories::in_memory_base_branch_repository::InMemoryBaseBranchRepository;
use crate::infrastructure::services::cli_git::CliGit;
use crate::infrastructure::services::no_trusted_roots::NoTrustedRoots;
use crate::infrastructure::services::notify_git_state_watcher::NotifyGitStateWatcher;
use crate::presentation::event_handlers::on_files_changed;
use crate::presentation::gateways::changes_updated_event::ChangesUpdatedEvent;
use crate::presentation::gateways::changes_updated_gateway;

#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::fake_git::FakeGit;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::fake_git_state_watcher::FakeGitStateWatcher;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::locate_hold::LocateHold;

/// How long one `git` call may take before it is killed.
pub const GIT_TIMEOUT: Duration = Duration::from_secs(15);
/// How the git state watcher groups a worktree's changes into one report.
pub const GIT_STATE_DEBOUNCE: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(300), Duration::from_millis(1_000));

/// The module's use cases, ready to call from entry points (Tauri commands, the `FilesChanged`
/// event handler).
pub struct ChangesHandlers {
    pub list_changes: ListChangesHandler,
    pub read_file_at_revision: ReadFileAtRevisionHandler,
    pub set_base_branch: SetBaseBranchHandler,
    pub list_worktree_changes: ListWorktreeChangesHandler,
    pub compare_worktrees: CompareWorktreesHandler,
    /// The files of a pull request, as pushed.
    pub list_pushed_changes: ListPushedChangesHandler,
    pub refresh_changes: RefreshChangesHandler,
    /// The git status of a worktree's files, for the file tree's colors.
    pub read_worktree_file_status: ReadWorktreeFileStatusHandler,
    /// The lines of a file that differ from `HEAD`, for the editor gutter.
    pub read_file_line_changes: ReadFileLineChangesHandler,
    /// Keeps a shown worktree's changes fresh (`list_changes` follows what it lists).
    pub follow_changes: FollowChangesHandler,
    /// Files changed in a followed worktree (the Files module's `FilesChanged`).
    pub note_working_tree_change: NoteWorkingTreeChangeHandler,
    /// Stops following every worktree (a page (re)loads, the app exits).
    pub unfollow_all_changes: UnfollowAllChangesHandler,
    roots: RootAllowList,
    updated: Arc<dyn EventBus<ChangesUpdated>>,
}

/// Every port of the module: git, what follows the git state of the shown worktrees and where
/// `ChangesUpdated` is published (`ChangesHandlers::new` passes the real ones and the module's
/// own bus; the tests pass fakes).
pub struct ChangesPorts {
    pub git: Arc<dyn Git>,
    pub watcher: Arc<dyn GitStateWatcher>,
    pub updated: Arc<dyn EventBus<ChangesUpdated>>,
}

impl ChangesHandlers {
    /// Production: `git` from `PATH`, each call bounded by `GIT_TIMEOUT`; git state is watched
    /// with `notify`. `ChangesUpdated` is published on a bus of the module's own (`updated()`).
    /// The filter drivers a repository's own config names, and the fetch of objects a partial
    /// clone lacks, only run in the folders `trusted` trusts.
    pub fn new(trusted: Arc<dyn TrustedRoots>) -> Self {
        Self::build(ChangesPorts {
            git: cli_git(GIT_TIMEOUT, trusted),
            watcher: git_state_watcher(),
            updated: Arc::new(BroadcastEventBus::<ChangesUpdated>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: ChangesPorts) -> Self {
        let ChangesPorts {
            git,
            watcher,
            updated,
        } = ports;
        let roots = RootAllowList::default();
        let followed = Arc::new(Mutex::new(FollowedWorktrees::default()));
        let bases = Arc::new(InMemoryBaseBranchRepository::default());
        let change_sets = Arc::new(ChangeSetReader::new(git.clone(), bases.clone()));
        Self {
            list_changes: ListChangesHandler::new(git.clone(), change_sets.clone(), roots.clone()),
            read_file_at_revision: ReadFileAtRevisionHandler::new(git.clone(), roots.clone()),
            set_base_branch: SetBaseBranchHandler::new(
                git.clone(),
                change_sets.clone(),
                bases,
                updated.clone(),
                roots.clone(),
            ),
            list_worktree_changes: ListWorktreeChangesHandler::new(
                git.clone(),
                change_sets,
                roots.clone(),
            ),
            compare_worktrees: CompareWorktreesHandler::new(git.clone(), roots.clone()),
            list_pushed_changes: ListPushedChangesHandler::new(git.clone(), roots.clone()),
            read_worktree_file_status: ReadWorktreeFileStatusHandler::new(
                git.clone(),
                roots.clone(),
            ),
            read_file_line_changes: ReadFileLineChangesHandler::new(git.clone(), roots.clone()),
            refresh_changes: RefreshChangesHandler::new(
                git.clone(),
                updated.clone(),
                roots.clone(),
            ),
            follow_changes: FollowChangesHandler::new(
                git,
                watcher.clone(),
                followed.clone(),
                ChangesAnnouncer::new(updated.clone()),
            ),
            note_working_tree_change: NoteWorkingTreeChangeHandler::new(
                watcher.clone(),
                followed.clone(),
            ),
            unfollow_all_changes: UnfollowAllChangesHandler::new(watcher, followed),
            roots,
            updated,
        }
    }

    /// Where `ChangesUpdated` is published (subscribe to follow the shown worktrees' changes).
    pub fn updated(&self) -> &dyn EventBus<ChangesUpdated> {
        self.updated.as_ref()
    }

    /// From now on, files that change in a followed worktree (`FilesChanged`, the Files module's
    /// watcher) refresh its changes too. Call once.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        files_changed: &dyn EventBus<FilesChanged>,
    ) -> Result<(), SharedError> {
        on_files_changed::start(
            files_changed.subscribe(),
            self.note_working_tree_change.clone(),
        )?;
        Ok(())
    }

    /// From now on only `known` folders are served (open projects' and live sessions' folders;
    /// a comparison also takes another worktree of their repository); until then any absolute
    /// folder is.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// A (re)loaded page starts with no followed worktree: the ones the previous page showed are
    /// no longer watched.
    pub fn release_page(&self) {
        let changes = self.unfollow_all_changes.handle(UnfollowAllChangesCommand);
        tracing::info!(changes, "followed changes released");
    }

    /// The app's exit: no worktree stays watched.
    pub fn shutdown(&self) {
        self.release_page();
    }
}

/// The production `Git` (`git` from `PATH`, each call killed past `timeout`), for
/// modules that need what git says about a folder through this module's contract: it is the
/// app's one git adapter. `trusted` is asked on each read of file contents or objects; not on
/// `locate`, `worktrees`, `current_branch` and `default_branch`.
pub fn cli_git(timeout: Duration, trusted: Arc<dyn TrustedRoots>) -> Arc<dyn Git> {
    cli_git_at(PathBuf::from("git"), timeout, trusted)
}

/// `cli_git` that takes every folder as untrusted: for modules that only ask which worktree or
/// branch a folder is on, and for the Project module, whose trust rules run on it (they must not
/// ask themselves).
pub fn restricted_cli_git(timeout: Duration) -> Arc<dyn Git> {
    cli_git(timeout, Arc::new(NoTrustedRoots))
}

/// The `Git` over the git CLI at `program` (tests use a fake, hanging git), each call
/// killed past `timeout`.
pub fn cli_git_at(
    program: PathBuf,
    timeout: Duration,
    trusted: Arc<dyn TrustedRoots>,
) -> Arc<dyn Git> {
    Arc::new(CliGit::new(program, timeout, trusted))
}

/// A production `GitStateWatcher` of its own (`notify`), for modules that follow the git state
/// of worktrees (refs, `HEAD`, index) through this module's contract: the Pulls module
/// refreshes a branch's pull request when its repository's refs change.
pub fn git_state_watcher() -> Arc<dyn GitStateWatcher> {
    Arc::new(NotifyGitStateWatcher::new(GIT_STATE_DEBOUNCE))
}

/// A production `GitStateWatcher` whose bursts are grouped by `windows` instead of
/// `GIT_STATE_DEBOUNCE` (tests pass short ones).
#[cfg(any(test, feature = "test-support"))]
pub fn debounced_git_state_watcher(windows: DebounceWindows) -> Arc<dyn GitStateWatcher> {
    Arc::new(NotifyGitStateWatcher::new(windows))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![ChangesUpdatedEvent]
}

/// Forwards `ChangesUpdated` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &ChangesHandlers,
) -> Result<(), SharedError> {
    changes_updated_gateway::start(app.clone(), handlers.updated.subscribe())?;
    Ok(())
}
