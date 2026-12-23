//! Provider module (TECHNICAL.md §3.5): the agent CLIs sessions run — Claude and Codex.
//!
//! - Detection: each provider's binary is looked up on `PATH` and asked `--version` (bounded by
//!   a timeout; a probe that does not answer is killed with its whole process group). A provider
//!   is available only when both succeed.
//! - Launch: `launch_plan` builds the command line of a *new* session — Claude:
//!   `claude --session-id <uuid> [--name <name>]`; Codex: plain `codex` — or of a *resumed* one
//!   (`LaunchMode::Resume`) — Claude: `claude --resume <uuid> [--name <name>]`; Codex:
//!   `codex resume <id>`. The `PlanLaunch` query resolves the binary on `PATH` and returns the
//!   `PlannedLaunch` (program, args, env, cwd) that the Sessions module hands to a terminal.
//!   A Claude session to resume whose conversation does not exist (`ClaudeConversationLocator` port:
//!   nobody wrote to it, so Claude saved nothing) is planned as a new one with the same id.
//! - Id discovery (`ProviderSessionLocator` port, `LocateProviderSession` query): Codex picks its
//!   own session id; it is read from the first line of its rollout file
//!   (`$CODEX_HOME/sessions/YYYY/MM/DD/rollout-*.jsonl`, matched by cwd and start time). The
//!   Codex home is given to `wiring` (`ProviderHandlers::new`); without it nothing is discovered.
//! - Handlers are synchronous; `ListProviders` blocks on the probes, so its Tauri command runs
//!   it on a blocking thread.
//!
//! - Activity: Claude sessions planned with an `ActivityHook` (given to `wiring`) get `--settings` subscribing their
//!   hooks to `tack-hook`, which writes each payload to the app's Unix socket tagged with the
//!   session's `TACK_SESSION_ID`; the `HookListener` (wiring) decodes it into a typed
//!   `ActivityReported` on the activity bus, read through the `ActivitySource` port.
//!
//! - Decisions (for the Inbox): a Claude `PermissionRequest` hook (`ClaudePermissionRequest`) waits
//!   on its connection when its frame carries a `request_id` (`awaiting`). The app answers it
//!   through the `HookDecisions` port (`HookListener::decisions`): allow (updated input,
//!   permanent rules), deny with a message, or no decision (the CLI's own prompt answers). A
//!   waiting hook that goes away first is published as `ProviderActivity::HookRequestClosed`,
//!   with whether its wait ran out (it says so before it ends) or was cut (`HookWaitEnd`).
//!   The CLI shows its own prompt meanwhile (a background subagent's only once the hook ended);
//!   whichever answers first wins (TECHNICAL.md §3.5 Provider, "Decisions").
//!
//! - Launch options (`LaunchOptions`, chosen per session): Claude `--permission-mode`
//!   (`default` passes none), `--model`, `--effort`; Codex `-s`, `-a`, `-m` or
//!   `--dangerously-bypass-approvals-and-sandbox`; extra arguments last, each its own argv entry
//!   (validated: no NUL, capped, never a flag the app passes itself: `ReservedLaunchArgument`).
//!   Dangerous flags among the extra arguments make the launch dangerous too
//!   (`LaunchOptions::is_dangerous`). Codex resume takes its flags after `resume`.
//!
//! - Models to choose from (`ListProviderModels`, `ModelCatalog` port): Claude's documented aliases
//!   (`ProviderModel::claude_aliases`, each the latest of its family) and the models Codex lists in
//!   the cache it keeps itself (`$CODEX_HOME/models_cache.json`, untrusted text, read at each
//!   call). No CLI runs and nothing goes to the network; a file that cannot be used means fewer
//!   models, never an error.
//!
//! - CLI compatibility: each provider's `--version` is compared with the release series the app
//!   was tested with (`TestedVersionRange`: Claude `2.1.x`, Codex `0.169.x`); the provider view
//!   carries it as `cliCompatibility` (`tested` / `untested` / `unknown`). Untested CLIs still
//!   run sessions; the UI shows a non-blocking notice.
//!
//! - The search path is the `PATH` of the `ProcessEnvironment` given to `wiring` (the app passes
//!   the user's login-shell environment, which a desktop launch may not have), read at each
//!   lookup; `--version` runs with it as its `PATH`.
//!
//! Contract: the queries, the views other modules name, the `BinaryLocator`, `ModelCatalog`,
//! `ProviderSessionLocator`, `ClaudeConversationLocator`, `ActivitySource` and `HookDecisions`
//! ports, the `ActivityReported` event, the domain types they name, the Tauri commands and
//! `wiring` (which, with the `test-support` feature, from `[dev-dependencies]` only, also gives the
//! ports test defaults).

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::mappers::launch_options_view::{
    ClaudeEffortView, ClaudePermissionModeView, CodexApprovalView, CodexSandboxView,
    LaunchOptionsView,
};
pub use application::mappers::provider_kind_view::ProviderKindView;
pub use application::mappers::provider_model_view::ProviderModelView;
pub use application::queries::list_provider_models_query::ListProviderModelsQuery;
pub use application::queries::list_providers_query::ListProvidersQuery;
pub use application::queries::locate_provider_session_query::LocateProviderSessionQuery;
pub use application::queries::plan_launch_query::PlanLaunchQuery;
pub use domain::events::activity_reported::ActivityReported;
pub use domain::model::activity_hook::{ActivityHook, HookRun};
pub use domain::model::launch_options::{
    ClaudeEffort, ClaudeLaunchOptions, ClaudePermissionMode, CodexApproval, CodexLaunchOptions,
    CodexSandbox, LaunchOptions,
};
pub use domain::model::provider_model::ProviderModel;
pub use domain::services::activity_source::ActivitySource;
pub use domain::services::binary_locator::BinaryLocator;
pub use domain::services::claude_conversation_locator::ClaudeConversationLocator;
pub use domain::services::hook_decisions::HookDecisions;
pub use domain::services::hook_settings_file::HookSettingsFile;
pub use domain::services::model_catalog::ModelCatalog;
pub use domain::services::provider_session_locator::ProviderSessionLocator;
pub use domain::types::claude_agent_answer::ClaudeAgentAnswer;
pub use domain::types::claude_hook::ClaudeHook;
pub use domain::types::claude_hook_event::ClaudeHookEvent;
pub use domain::types::claude_permission_request::ClaudePermissionRequest;
pub use domain::types::claude_subagent::ClaudeSubagent;
pub use domain::types::claude_tool::ClaudeTool;
pub use domain::types::claude_tool_use::ClaudeToolUse;
pub use domain::types::codex_notification::CodexNotification;
pub use domain::types::codex_notify_event::CodexNotifyEvent;
pub use domain::types::conversation_presence::ConversationPresence;
pub use domain::types::hook_decision_error::HookDecisionError;
pub use domain::types::hook_request_id::HookRequestId;
pub use domain::types::hook_stamp::HookStamp;
pub use domain::types::hook_wait_end::HookWaitEnd;
pub use domain::types::launch_mode::LaunchMode;
pub use domain::types::permission_decision::PermissionDecision;
pub use domain::types::planned_launch::PlannedLaunch;
pub use domain::types::provider_activity::ProviderActivity;
pub use domain::types::provider_error::ProviderError;
pub use domain::types::provider_kind::ProviderKind;
pub use domain::types::version_probe_error::VersionProbeError;
pub use presentation::commands::list_provider_models::list_provider_models;
pub use presentation::commands::list_providers::list_providers;
