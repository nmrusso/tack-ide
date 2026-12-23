//! Session module (TECHNICAL.md §3.5 Session, §4.1, §4.3): the core of the app. A session is a
//! provider CLI (Claude, Codex) running in its own terminal at the root of a project, under a
//! name the user may give it.
//!
//! - Create: the session is saved `Starting` (Claude gets a session id chosen here, passed with
//!   `--session-id`; the name with `--name`), `SessionCreated` is published, then its CLI starts
//!   in a terminal: `Running`, or `Failed` with the reason.
//! - Sessions reach the Provider and Terminal modules only behind the `SessionTerminals` port,
//!   and the Project module behind `ProjectRoots`; their adapters use those modules' contracts
//!   (handlers through `wiring`), never their internals.
//! - Exit: `TerminalExited` → event handler → `ChangeSessionStatus` → `Exited(code)`. Only the
//!   session's current terminal counts (a restart leaves the old one behind).
//! - Close: ends the terminal's whole process session; a closed session changes no more.
//!   `ProjectClosed` closes the project's sessions.
//! - Every change is a `SessionEvent` on one bus (so subscribers see them in order) and reaches
//!   the UI as `SessionChangedEvent` (`session-changed`).
//! - Persistence (TECHNICAL.md §4.2, §6): every change is saved in SQLite (`sessions`).
//!   Quitting the app does not close a session; only the user does (`closed_at`). On start the
//!   sessions left open are loaded without a terminal: one whose CLI was live (starting,
//!   running, working, waiting or idle) is `Interrupted` (exited and failed ones keep their
//!   status, code and message), ready to be restored. Sessions the user closed stay in the table
//!   and are not loaded.
//! - Restore (TECHNICAL.md §4.2): `ListRestorableSessions` lists the open sessions the previous
//!   run left (each with its project and whether it can be restored); `RestoreSession` resumes
//!   one (one call per session, each with its own output channel: Claude
//!   `claude --resume <uuid> [--name]`, Codex `codex resume <id>`), opening its project again
//!   if needed; `DiscardRestorableSessions` closes the ones the user does not want back. A Codex
//!   session can only be resumed once its id was bound: when it starts running,
//!   `BindProviderSession` waits for its rollout file (providers' `LocateProviderSession`).
//! - Quit: `InterruptSessions` (sent by the composition root before the terminals are killed)
//!   saves the live sessions `Interrupted`, so their terminals' exits do not mark them exited.
//! - A database that only accepts reads makes every change fail with `StorageReadOnly`
//!   (`storageReadOnly` for the UI); nothing changes in memory either.
//! - Activity (TECHNICAL.md §3.5 Provider, Status): what the CLIs report (Claude hooks,
//!   Codex `notify`, through the `SessionActivityFeed` port over the Provider module) sets
//!   Working / Waiting(reason) / Idle; the terminal's output activity (byte counts, polled by a
//!   job) is the fallback. The rules are `Session`'s. Waiting, or Idle after a long turn, asks
//!   for attention: an OS notification unless the user looks at that session; clicking it
//!   emits `focus-session`. `next_waiting_session` serves `Ctrl+Shift+J`.
//! - Provider session id (integration): a Codex session binds the `thread-id` its `notify`
//!   names (its rollout file stays the fallback); a Claude session follows the id its CLI
//!   reports when a conversation starts (new after `/clear`). Both are saved and announced
//!   (`ProviderSessionBound` → `providerSessionBound`).
//! - Location: every report names the folder its CLI works in; `session_location` answers
//!   where a session's agent works now and the branch checked out there (the Changes module's
//!   git reader, through its contract), for the status bar.
//! - Worktrees (TECHNICAL.md §3.5 Project, "The session owns the worktree"): only the
//!   session's main agent moves it — a hook's `cwd` (none for a hook fired inside a subagent),
//!   `EnterWorktree` / `ExitWorktree`; its moves are matched against its project's worktrees
//!   (the Project module's `FindContainingWorktree`, over the `ProjectWorktrees` port): the
//!   match is its active worktree (`activeWorktree`, `SessionWorkContextChanged` →
//!   `session-changed` `workContextChanged`). A subagent's work, or the paths a tool call
//!   touches, never move the session (subagents have their own, Agents module). The worktree it
//!   works in (`workWorktree`, TECHNICAL.md §3.5 Session, "Location") is the linked one it last
//!   moved into (`ProjectWorktrees::kind_of` tells the main one apart): kept while it is back in
//!   the main checkout or in no worktree, saved, brought back by a set, dropped when it closes;
//!   its pull request is that worktree's. A Codex session's
//!   folder is polled from its process every `LOCATION_POLL` (`PollSessionLocations`) and
//!   follows the same rule as a hook's `cwd`. `CreateSession` creates the session's worktree
//!   first when its project's worktree mode says so (`create`, or `ask` and `worktree.create`).
//! - Messages: `SendToSession` (other modules) writes a message to a session's CLI
//!   as one bracketed paste (control characters dropped; nothing left, nothing written) and,
//!   when `submit`, submits it with Enter after `SUBMIT_PAUSE`. A working agent's CLI queues it
//!   (`InputDelivery::Queued`); a session whose CLI does not run, or whose agent waits for an
//!   answer to its own prompt, refuses it (`InputRefused` with its `InputBlocker`). The UI's
//!   `type_into_session` (a catalog `/skill ` for the user to finish) is `SendToSession` with
//!   `submit: false` (`TypeIntoSessionCommand` converts into it).
//! - Session sets (TECHNICAL.md §3.5 Session sets): `SaveSessionSet` puts a project's
//!   open sessions away under a name (each one's options, folder, worktree and conversation id,
//!   plus the UI's pane layout) and, parking, closes them; `SaveSessionForLater` puts one away
//!   under its own name and closes it; `RestoreSessionSet` brings each back as the session it
//!   was, awaiting its launch (the UI resumes it with `RestoreSession`, or starts it
//!   fresh with `RestartSession` when there is no conversation); `UpdateSessionSet`,
//!   `RenameSessionSet`, `DeleteSessionSet`, `ListSessionSets`. Sets live in SQLite
//!   (`session_sets`); changes reach the UI as `session-sets-changed`.
//! - Gone: `IsSessionGone` (other modules: Documents, before dropping what they keep of a session)
//!   says yes only for one known to be closed and in no saved set; a row that could not be read
//!   is no proof.
//! - Processes: `ListSessionProcesses` (other modules: Resources) names each open session's
//!   project and the pid its CLI runs as (the Terminal module's `FindTerminalProcess`).
//! - Output: a session's terminal writes to its `SessionStream`, which keeps its last bytes and
//!   hands each chunk to the page's channel, waiting while the page has too much unread (the
//!   Terminal module's limit). A reloaded page releases every channel and attaches again
//!   (`AttachSessionOutput`): its recent output first, then live.
//! - Create and restart start a process: their Tauri commands run them on a blocking thread; the
//!   rest are synchronous (one local SQLite write).
//!
//! Contract: the events, ports, commands/query, views, the domain types they name, the Tauri
//! commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::attach_session_output_command::AttachSessionOutputCommand;
pub use application::commands::bind_provider_session_command::BindProviderSessionCommand;
pub use application::commands::change_session_status_command::ChangeSessionStatusCommand;
pub use application::commands::close_session_command::CloseSessionCommand;
pub use application::commands::create_session_command::CreateSessionCommand;
pub use application::commands::delete_session_set_command::DeleteSessionSetCommand;
pub use application::commands::discard_restorable_sessions_command::DiscardRestorableSessionsCommand;
pub use application::commands::interrupt_sessions_command::InterruptSessionsCommand;
pub use application::commands::notify_session_attention_command::{
    AskingSubagent, NotifySessionAttentionCommand,
};
pub use application::commands::poll_session_locations_command::PollSessionLocationsCommand;
pub use application::commands::release_session_outputs_command::ReleaseSessionOutputsCommand;
pub use application::commands::rename_session_command::RenameSessionCommand;
pub use application::commands::rename_session_set_command::RenameSessionSetCommand;
pub use application::commands::reorder_sessions_command::ReorderSessionsCommand;
pub use application::commands::report_session_activity_command::ReportSessionActivityCommand;
pub use application::commands::restart_session_command::RestartSessionCommand;
pub use application::commands::restore_session_command::RestoreSessionCommand;
pub use application::commands::restore_session_set_command::RestoreSessionSetCommand;
pub use application::commands::resync_session_activity_command::ResyncSessionActivityCommand;
pub use application::commands::save_session_for_later_command::SaveSessionForLaterCommand;
pub use application::commands::save_session_set_command::SaveSessionSetCommand;
pub use application::commands::send_to_session_command::SendToSessionCommand;
pub use application::commands::set_active_session_command::SetActiveSessionCommand;
pub use application::commands::set_notification_texts_command::SetNotificationTextsCommand;
pub use application::commands::set_window_focus_command::SetWindowFocusCommand;
pub use application::commands::suspend_project_sessions_command::SuspendProjectSessionsCommand;
pub use application::commands::track_session_output_command::TrackSessionOutputCommand;
pub use application::commands::type_into_session_command::TypeIntoSessionCommand;
pub use application::commands::update_session_set_command::UpdateSessionSetCommand;
pub use application::mappers::launch_failure_view::LaunchFailureView;
pub use application::mappers::location_source_view::LocationSourceView;
pub use application::mappers::restorable_session_view::RestorableSessionView;
pub use application::mappers::restore_blocker_view::RestoreBlockerView;
pub use application::mappers::session_location_view::SessionLocationView;
pub use application::mappers::session_process_view::SessionProcessView;
pub use application::mappers::session_set_entry_error_view::SessionSetEntryErrorView;
pub use application::mappers::session_set_entry_restore_view::SessionSetEntryRestoreView;
pub use application::mappers::session_set_entry_view::SessionSetEntryView;
pub use application::mappers::session_set_kind_view::SessionSetKindView;
pub use application::mappers::session_set_restore_view::SessionSetRestoreView;
pub use application::mappers::session_set_view::SessionSetView;
pub use application::mappers::session_status_view::SessionStatusView;
pub use application::mappers::session_view::SessionView;
pub use application::mappers::wait_reason_view::WaitReasonView;
pub use application::mappers::worktree_choice_view::WorktreeChoiceView;
pub use application::ports::attention_notifier::AttentionNotifier;
pub use application::ports::branch_lookup::BranchLookup;
pub use application::ports::launch_options_memory::LaunchOptionsMemory;
pub use application::ports::project_roots::ProjectRoots;
pub use application::ports::project_worktrees::ProjectWorktrees;
pub use application::ports::provider_session_discovery::ProviderSessionDiscovery;
pub use application::ports::session_activity_feed::SessionActivityFeed;
pub use application::ports::session_output::SessionOutput;
pub use application::ports::session_terminals::SessionTerminals;
pub use application::queries::find_session_project_query::FindSessionProjectQuery;
pub use application::queries::find_session_provider_query::FindSessionProviderQuery;
pub use application::queries::is_session_gone_query::IsSessionGoneQuery;
pub use application::queries::list_open_sessions_query::ListOpenSessionsQuery;
pub use application::queries::list_restorable_sessions_query::ListRestorableSessionsQuery;
pub use application::queries::list_session_folders_query::ListSessionFoldersQuery;
pub use application::queries::list_session_processes_query::ListSessionProcessesQuery;
pub use application::queries::list_session_sets_query::ListSessionSetsQuery;
pub use application::queries::next_waiting_session_query::NextWaitingSessionQuery;
pub use application::queries::session_location_query::SessionLocationQuery;
pub use application::queries::suggest_session_name_query::SuggestSessionNameQuery;
pub use domain::events::provider_session_bound::ProviderSessionBound;
pub use domain::events::session_attention_requested::SessionAttentionRequested;
pub use domain::events::session_closed::SessionClosed;
pub use domain::events::session_created::SessionCreated;
pub use domain::events::session_event::SessionEvent;
pub use domain::events::session_location_changed::SessionLocationChanged;
pub use domain::events::session_renamed::SessionRenamed;
pub use domain::events::session_sets_changed::SessionSetsChanged;
pub use domain::events::session_status_changed::SessionStatusChanged;
pub use domain::events::session_suspended::SessionSuspended;
pub use domain::events::session_work_context_changed::SessionWorkContextChanged;
pub use domain::model::provider_session_id::ProviderSessionId;
pub use domain::model::session_name::SessionName;
pub use domain::types::activity_feed_item::ActivityFeedItem;
pub use domain::types::activity_timings::ActivityTimings;
pub use domain::types::attention_notice::AttentionNotice;
pub use domain::types::attention_reason::AttentionReason;
pub use domain::types::input_blocker::InputBlocker;
pub use domain::types::input_delivery::InputDelivery;
pub use domain::types::launch_failure::LaunchFailure;
pub use domain::types::location_source::LocationSource;
pub use domain::types::pasted_text::PastedText;
pub use domain::types::project_location::ProjectLocation;
pub use domain::types::report_order::ReportOrder;
pub use domain::types::reported_activity::ReportedActivity;
pub use domain::types::restore_blocker::RestoreBlocker;
pub use domain::types::session_activity::SessionActivity;
pub use domain::types::session_error::SessionError;
pub use domain::types::session_launch::SessionLaunch;
pub use domain::types::session_snapshot::SessionSnapshot;
pub use domain::types::session_status::SessionStatus;
pub use domain::types::terminal_ref::TerminalRef;
pub use domain::types::wait_reason::WaitReason;
pub use domain::types::worktree_kind::WorktreeKind;
pub use presentation::commands::attach_session_output::attach_session_output;
pub use presentation::commands::close_session::close_session;
pub use presentation::commands::create_session::create_session;
pub use presentation::commands::delete_session_set::delete_session_set;
pub use presentation::commands::discard_restorable_sessions::discard_restorable_sessions;
pub use presentation::commands::list_open_sessions::list_open_sessions;
pub use presentation::commands::list_restorable_sessions::list_restorable_sessions;
pub use presentation::commands::list_session_sets::list_session_sets;
pub use presentation::commands::next_waiting_session::next_waiting_session;
pub use presentation::commands::rename_session::rename_session;
pub use presentation::commands::rename_session_set::rename_session_set;
pub use presentation::commands::reorder_sessions::reorder_sessions;
pub use presentation::commands::restart_session::restart_session;
pub use presentation::commands::restore_session::restore_session;
pub use presentation::commands::restore_session_set::restore_session_set;
pub use presentation::commands::save_session_for_later::save_session_for_later;
pub use presentation::commands::save_session_set::save_session_set;
pub use presentation::commands::session_command_error::{SessionCommandError, SessionErrorKind};
pub use presentation::commands::session_location::session_location;
pub use presentation::commands::set_active_session::set_active_session;
pub use presentation::commands::suggest_session_name::suggest_session_name;
pub use presentation::commands::type_into_session::type_into_session;
pub use presentation::commands::update_session_set::update_session_set;
/// The session id is the kernel's (every module names sessions with it); re-exported as part of
/// this module's contract.
pub use shared::SessionId;
