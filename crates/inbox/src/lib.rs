//! Inbox module (TECHNICAL.md §3.5 Inbox): everything waiting for the user — permission requests, questions
//! (`AskUserQuestion`) and plan approvals (`ExitPlanMode`) of every session **and every
//! subagent** — in one list, answerable from the app.
//!
//! - Requests: a Claude `PermissionRequest` hook whose `tack-hook` waits for the app's
//!   decision (`providers::ClaudePermissionRequest::awaiting`) becomes a `PendingRequest` of its
//!   session (`SessionRequests`), kind by tool (permission / question / plan), with the
//!   requesting subagent (`agent_id`, `agent_type`, and its description from the Agents module).
//!   Its view types the tool input and names the fields it does not show (`unshown_fields`): an
//!   allow approves them too.
//! - Answers (`AnswerPendingRequest`): the request decides what an answer sends to Claude
//!   (`PendingRequest::decide`: allow, allow always with one of Claude's suggestions, deny with a
//!   message, a question's answers; a plan can only be sent back — approving it needs the
//!   terminal) and the decision goes to its hook through `providers::HookDecisions`.
//! - Answered elsewhere: Claude shows its own prompt meanwhile (not a background subagent's:
//!   only once its hook ended) and takes the first answer
//!   (TECHNICAL.md §3.5 Inbox, "Terminal first"). The request leaves the inbox when its call finishes
//!   (`PostToolUse(Failure)` of the same agent, tool and input — the request carries no
//!   `tool_use_id`), when its hook ends (Esc, an interrupted turn, the CLI exiting:
//!   `HookRequestClosed`), when its agent's turn ends (`Stop` for the main agent,
//!   `SubagentStop`), when the session ends, closes or its CLI no longer runs; its hook is then released so it exits.
//!   A subagent's request whose hook waited in full stays (an `OpenSession` item): Claude now
//!   shows its prompt, so it is answered there, and it leaves when the subagent goes on or ends.
//! - Codex cannot be answered from outside: a Codex session waiting (its status) is an
//!   `OpenSession` item.
//! - Subagents: every change tells the Agents module which subagents wait for the user (port
//!   `SubagentWaits`), and a subagent's new request is notified once by the system while the user
//!   looks elsewhere (`NotifySubagentRequest`, port `SubagentAttention` over the Session module).
//! - Every change of a session's requests is `PendingRequestsChanged`, to the UI as
//!   `PendingRequestsChangedEvent` (`pending-requests-changed`, every window). State is in memory.
//!
//! Contract: the commands/queries, the views, the ports, the event, the Tauri commands and
//! `wiring`. The commands only the module's own event handlers send (`RecordRequestActivity`,
//! `TrackSessionWaiting`, `ForgetSessionRequests`) are exported only with the `test-support`
//! feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::answer_pending_request_command::AnswerPendingRequestCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::forget_session_requests_command::ForgetSessionRequestsCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::record_request_activity_command::RecordRequestActivityCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::track_session_waiting_command::TrackSessionWaitingCommand;
pub use application::mappers::notebook_edit_mode_view::NotebookEditModeView;
pub use application::mappers::pending_request_kind_view::PendingRequestKindView;
pub use application::mappers::pending_request_view::PendingRequestView;
pub use application::mappers::permission_suggestion_view::{
    PermissionRuleView, PermissionSuggestionView,
};
pub use application::mappers::request_answer_view::RequestAnswerView;
pub use application::mappers::request_detail_view::RequestDetailView;
pub use application::ports::session_providers::SessionProviders;
pub use application::ports::subagent_attention::SubagentAttention;
pub use application::ports::subagent_directory::SubagentDirectory;
pub use application::ports::subagent_waits::SubagentWaits;
pub use application::queries::list_pending_requests_query::ListPendingRequestsQuery;
pub use domain::events::pending_requests_changed::PendingRequestsChanged;
pub use domain::types::inbox_error::InboxError;
pub use domain::types::request_kind::RequestKind;
pub use domain::types::waiting_subagent::WaitingSubagent;
pub use presentation::commands::answer_pending_request::answer_pending_request;
pub use presentation::commands::inbox_command_error::InboxCommandError;
pub use presentation::commands::list_pending_requests::list_pending_requests;
