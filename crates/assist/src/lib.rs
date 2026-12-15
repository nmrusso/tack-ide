//! Assist module (TECHNICAL.md §3.5 Assistant): the editor's code assistant, on the user's
//! own Claude Code (`claude -p`) or Codex (`codex exec`) — their subscription, CLAUDE.md /
//! AGENTS.md, skills and settings; no API key of its own.
//!
//! - `startAssist` takes the file, its language, the selection (with its lines) or the cursor,
//!   the code around it, the instruction, `@` mentions (read through the Files module, inside
//!   the root) and an optional follow-up, and answers `{ requestId }` at once. The provider and
//!   model come from the request, else Settings → Assistant (read on every request), like the
//!   project context and the timeout.
//! - The prompt (`assist_prompt_composer`, pure) asks an Edit for only the code, between two
//!   marker lines unique to the request, and an Ask for Markdown; the answer is parsed
//!   tolerantly (`assist_response_parser`: prose and fences around the code are dropped; missing
//!   markers are `badOutput`).
//! - In a root the user does not trust (`shared::TrustedRoots`, required by `wiring`) the project
//!   context is never loaded, whatever Settings say (Claude: `--safe-mode`).
//! - The CLI runs read-only (Claude: only Read/Grep/Glob, `dontAsk`, no MCP; Codex: read-only
//!   sandbox) in the root (the file's worktree, so its instructions apply), found on the
//!   login-shell `PATH`, not saved as a session. Its whole process group is killed when the
//!   request is cancelled (`cancelAssist`) or times out, and when the app exits.
//! - Progress is published as `AssistProgressed` and reaches the UI as `assist-progress`
//!   (`text`, `tool`, then `done` or `error` with a kind: `cliMissing`, `notAuthenticated`,
//!   `rateLimited`, `timeout`, `cancelled`, `badOutput`, `failed`).
//! - The assistant never writes a file: the editor applies the result to its buffer.
//!
//! Contract: the commands, the views, the event, the ports (engines, project files, Settings →
//! Assistant) with the domain model and types they name, the error, the Tauri commands and
//! `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::cancel_all_assists_command::CancelAllAssistsCommand;
pub use application::commands::cancel_assist_command::CancelAssistCommand;
pub use application::commands::start_assist_command::StartAssistCommand;
pub use application::mappers::assist_follow_up_view::AssistFollowUpView;
pub use application::mappers::assist_mode_view::AssistModeView;
pub use application::mappers::assist_started_view::AssistStartedView;
pub use application::mappers::assist_target_view::AssistTargetView;
pub use application::ports::assist_engine::{AssistEngine, EngineReport};
pub use application::ports::assistant_preferences::AssistantPreferences;
pub use application::ports::project_files::ProjectFiles;
pub use domain::events::assist_progressed::AssistProgressed;
pub use domain::model::assist_cancellation::AssistCancellation;
pub use domain::model::assist_outcome::AssistOutcome;
pub use domain::model::assistant_defaults::AssistantDefaults;
pub use domain::types::assist_error::AssistError;
pub use domain::types::assist_failure::AssistFailure;
pub use domain::types::assist_failure_kind::AssistFailureKind;
pub use domain::types::assist_progress::AssistProgress;
pub use domain::types::engine_event::EngineEvent;
pub use domain::types::engine_run::EngineRun;
pub use domain::types::root_trust::RootTrust;
pub use presentation::commands::assist_command_error::{AssistCommandError, AssistErrorKind};
pub use presentation::commands::cancel_assist::cancel_assist;
pub use presentation::commands::start_assist::start_assist;
