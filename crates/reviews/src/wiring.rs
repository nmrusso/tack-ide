//! Builds the Reviews module: the comment store (SQLite), the adapters onto the Session, Agents
//! and Changes modules, and every handler. The composition root manages `ReviewHandlers` as
//! Tauri state, registers `ui_events()`, then (once the app is set up) calls
//! `start_event_handlers` with the Changes module's bus and `forward_events_to_ui`.
//! `ReviewCommentsChanged` is published on the module's own bus (`events()`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), comments can
//! also be kept in memory (`ReviewCommentStore::in_memory`).

use std::sync::Arc;

use agents::wiring::AgentHandlers;
use changes::ChangesUpdated;
use sessions::wiring::SessionHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::handlers::add_review_comment_handler::AddReviewCommentHandler;
use crate::application::handlers::delete_review_comment_handler::DeleteReviewCommentHandler;
use crate::application::handlers::list_review_comments_handler::ListReviewCommentsHandler;
use crate::application::handlers::preview_review_handler::PreviewReviewHandler;
use crate::application::handlers::reanchor_review_comments_handler::ReanchorReviewCommentsHandler;
use crate::application::handlers::send_review_handler::SendReviewHandler;
use crate::application::handlers::update_review_comment_handler::UpdateReviewCommentHandler;
use crate::application::ports::review_sessions::ReviewSessions;
use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::ports::worktree_files::WorktreeFiles;
use crate::application::services::review_assembly::ReviewAssembly;
use crate::application::services::review_comments::ReviewComments;
use crate::domain::events::review_comments_changed::ReviewCommentsChanged;
use crate::domain::repositories::review_comment_repository::ReviewCommentRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_review_comment_repository::InMemoryReviewCommentRepository;
use crate::infrastructure::repositories::sqlite_review_comment_repository::SqliteReviewCommentRepository;
use crate::infrastructure::services::git_worktree_files::GitWorktreeFiles;
use crate::infrastructure::services::module_review_sessions::ModuleReviewSessions;
use crate::infrastructure::services::module_subagent_directory::ModuleSubagentDirectory;
use crate::presentation::event_handlers::on_changes_updated;
use crate::presentation::gateways::review_comments_changed_event::ReviewCommentsChangedEvent;
use crate::presentation::gateways::review_comments_changed_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands, the
/// `ChangesUpdated` event handler).
#[derive(Clone)]
pub struct ReviewHandlers {
    pub add_review_comment: AddReviewCommentHandler,
    pub update_review_comment: UpdateReviewCommentHandler,
    pub delete_review_comment: DeleteReviewCommentHandler,
    pub list_review_comments: ListReviewCommentsHandler,
    pub preview_review: PreviewReviewHandler,
    pub send_review: SendReviewHandler,
    /// A worktree's files changed (the Changes module's `ChangesUpdated`).
    pub reanchor_review_comments: ReanchorReviewCommentsHandler,
    events: Arc<dyn EventBus<ReviewCommentsChanged>>,
}

/// Where comments are kept.
pub struct ReviewCommentStore(Arc<dyn ReviewCommentRepository>);

impl ReviewCommentStore {
    /// Saved in `pool` (`review_comments`), across restarts.
    pub fn sqlite(pool: SqlitePool) -> Self {
        Self(Arc::new(SqliteReviewCommentRepository::new(pool)))
    }

    /// In memory only (the application tests).
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory() -> Self {
        Self(Arc::new(InMemoryReviewCommentRepository::default()))
    }
}

/// Every port of the module: where comments are kept, the sessions reviews go to, the
/// subagents they name, the worktrees' files, the clock and where `ReviewCommentsChanged` is
/// published (`ReviewHandlers::new` passes the real ones and the module's own bus; the tests
/// pass fakes).
pub struct ReviewPorts {
    pub comments: ReviewCommentStore,
    pub sessions: Arc<dyn ReviewSessions>,
    pub subagents: Arc<dyn SubagentDirectory>,
    pub files: Arc<dyn WorktreeFiles>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventBus<ReviewCommentsChanged>>,
}

impl ReviewHandlers {
    /// Production: comments are saved in `pool`; reviews go to the sessions of `sessions`
    /// (clones share their state), subagents are named from `agents`, files are read through
    /// the Changes module's git port. `ReviewCommentsChanged` is published on a bus of the
    /// module's own (`events()`).
    pub fn new(
        pool: SqlitePool,
        sessions: &SessionHandlers,
        agents: &AgentHandlers,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(ReviewPorts {
            comments: ReviewCommentStore::sqlite(pool),
            sessions: Arc::new(ModuleReviewSessions::new(sessions.clone())),
            subagents: Arc::new(ModuleSubagentDirectory::new(agents.clone())),
            files: Arc::new(GitWorktreeFiles::new(changes::wiring::restricted_cli_git(
                changes::wiring::GIT_TIMEOUT,
            ))),
            clock,
            events: Arc::new(BroadcastEventBus::<ReviewCommentsChanged>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: ReviewPorts) -> Self {
        let ReviewPorts {
            comments,
            sessions,
            subagents,
            files,
            clock,
            events,
        } = ports;
        let comments = ReviewComments::new(comments.0, clock, events.clone());
        let assembly = ReviewAssembly::new(comments.clone(), subagents);
        Self {
            add_review_comment: AddReviewCommentHandler::new(comments.clone(), sessions.clone()),
            update_review_comment: UpdateReviewCommentHandler::new(comments.clone()),
            delete_review_comment: DeleteReviewCommentHandler::new(comments.clone()),
            list_review_comments: ListReviewCommentsHandler::new(comments.clone()),
            preview_review: PreviewReviewHandler::new(assembly.clone()),
            send_review: SendReviewHandler::new(comments.clone(), assembly, sessions),
            reanchor_review_comments: ReanchorReviewCommentsHandler::new(comments, files),
            events,
        }
    }

    /// Where `ReviewCommentsChanged` is published (subscribe to follow the comments).
    pub fn events(&self) -> &dyn EventBus<ReviewCommentsChanged> {
        self.events.as_ref()
    }

    /// From now on, a worktree whose changes were updated (`ChangesUpdated`) re-anchors its
    /// unsent comments. Call once, on the async runtime's side.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        changes_updated: &dyn EventBus<ChangesUpdated>,
    ) -> Result<(), SharedError> {
        on_changes_updated::start(
            changes_updated.subscribe(),
            self.reanchor_review_comments.clone(),
        )
    }
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![ReviewCommentsChangedEvent]
}

/// Forwards `ReviewCommentsChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &ReviewHandlers,
) -> Result<(), SharedError> {
    review_comments_changed_gateway::start(app.clone(), handlers.events.subscribe())
}
