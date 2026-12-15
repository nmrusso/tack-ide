//! Runs module (TECHNICAL.md §3.5 Runs, Preview): run the project's program inside the
//! app, see its output and its UI next to the session, and hand marks of that UI to the agent.
//!
//! - Run configurations per project: detected in the context's worktree (`package.json`
//!   scripts with the package manager its lockfile tells, Cargo binaries of the root package
//!   and workspace members, Makefile targets, Docker Compose files) plus the user's own (a
//!   shell command, a folder relative to the worktree, variables, a port variable with its
//!   default port, a URL pattern), saved in SQLite (`run_configurations`). A saved change of a
//!   detected one keeps its key and stands in its place.
//! - A run is a configuration running in a worktree, in a plain terminal of the context's
//!   session (the Terminal module's `StartTerminal`, `/bin/sh -c <command>`): one per
//!   configuration and worktree, several at once. Stop ends its whole process group (the
//!   Terminal module's kill: hang-up, then a forced kill); restart keeps its id and port. Its
//!   terminal's exit (`TerminalExited`) ends it: `exited` with the code, or `stopped`.
//! - Ports: a configuration with a port variable gets its default port when free, else the
//!   next free one (`default+1`…), never one another live run holds, in that variable.
//! - URL: the first loopback `http(s)://` URL of its output (colors removed; a wildcard host
//!   reads as `localhost`), or what the configuration's pattern finds.
//! - Output: kept (the last 512 KiB) and streamed to the view attached last
//!   (`attach_run_output`), which the process waits for when it prints faster than that view
//!   reads (`shared::OutputFlow`); writes and resizes go through the Terminal module's commands with
//!   the run's `terminalId`.
//! - Runs live in memory: not restored on startup; the app's exit kills every terminal, runs
//!   included. Every change is `RunsChanged` (every run) → `runs-changed`.
//! - Preview: an embedded browser (a child webview of the app's window, the `PreviewHost`
//!   port implemented by the desktop app) on a run's URL or a loopback URL — never the app's
//!   own origin — at a DOM rect, with its worktree's own profile; shown, hidden, suspended
//!   while an overlay is open; navigated (URL, back, forward, reload). Element and Capture
//!   modes mark an element or a region; the page's pick (untrusted) counts only while picking,
//!   the mark is captured natively and saved as a PNG under the app's data folder
//!   (`PreviewPicked` → `preview-picked`). Navigation and app shortcuts pressed in a preview
//!   come from the host (`preview-navigated`, `preview-key-pressed`).
//! - Annotations (snapshot, page, selector, size, source, note) are typed into the context's
//!   session prompt through the Session module's `SendToSession`, not submitted; a subagent's
//!   context goes to its parent session, naming it.
//!
//! Contract: the events, the ports, the commands/queries, the views, the domain model and
//! types the ports and events name, the Tauri commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::attach_run_output_command::AttachRunOutputCommand;
pub use application::commands::capture_preview_command::CapturePreviewCommand;
pub use application::commands::close_all_previews_command::CloseAllPreviewsCommand;
pub use application::commands::close_preview_command::ClosePreviewCommand;
pub use application::commands::delete_run_configuration_command::DeleteRunConfigurationCommand;
pub use application::commands::forget_run_command::ForgetRunCommand;
pub use application::commands::navigate_preview_command::NavigatePreviewCommand;
pub use application::commands::open_preview_command::OpenPreviewCommand;
pub use application::commands::record_preview_pick_command::RecordPreviewPickCommand;
pub use application::commands::record_run_exit_command::RecordRunExitCommand;
pub use application::commands::restart_run_command::RestartRunCommand;
pub use application::commands::save_run_configuration_command::SaveRunConfigurationCommand;
pub use application::commands::send_preview_annotations_command::SendPreviewAnnotationsCommand;
pub use application::commands::set_preview_bounds_command::SetPreviewBoundsCommand;
pub use application::commands::set_preview_visible_command::SetPreviewVisibleCommand;
pub use application::commands::start_preview_picking_command::StartPreviewPickingCommand;
pub use application::commands::start_run_command::StartRunCommand;
pub use application::commands::stop_all_runs_command::StopAllRunsCommand;
pub use application::commands::stop_preview_picking_command::StopPreviewPickingCommand;
pub use application::commands::stop_run_command::StopRunCommand;
pub use application::commands::suspend_previews_command::SuspendPreviewsCommand;
pub use application::mappers::annotations_sent_view::AnnotationsSentView;
pub use application::mappers::message_delivery_view::MessageDeliveryView;
pub use application::mappers::pick_mode_view::PickModeView;
pub use application::mappers::preview_annotation_view::PreviewAnnotationView;
pub use application::mappers::preview_navigation_view::PreviewNavigationView;
pub use application::mappers::preview_rect_view::PreviewRectView;
pub use application::mappers::preview_view::PreviewView;
pub use application::mappers::run_configuration_view::RunConfigurationView;
pub use application::mappers::run_env_var_view::RunEnvVarView;
pub use application::mappers::run_origin_view::RunOriginView;
pub use application::mappers::run_port_view::RunPortView;
pub use application::mappers::run_status_view::RunStatusView;
pub use application::mappers::run_view::RunView;
pub use application::mappers::snapshot_area_view::SnapshotAreaView;
pub use application::ports::port_probe::PortProbe;
pub use application::ports::preview_files::PreviewFiles;
pub use application::ports::preview_host::PreviewHost;
pub use application::ports::run_output::RunOutput;
pub use application::ports::run_source_files::RunSourceFiles;
pub use application::ports::run_terminals::RunTerminals;
pub use application::ports::session_prompt::SessionPrompt;
pub use application::ports::subagent_directory::SubagentDirectory;
pub use application::queries::list_run_configurations_query::ListRunConfigurationsQuery;
pub use application::queries::list_runs_query::ListRunsQuery;
pub use application::queries::read_preview_snapshot_query::ReadPreviewSnapshotQuery;
pub use domain::events::preview_event::PreviewEvent;
pub use domain::events::preview_key_pressed::PreviewKeyPressed;
pub use domain::events::preview_navigated::PreviewNavigated;
pub use domain::events::runs_changed::RunsChanged;
pub use domain::model::navigation_guard::NavigationGuard;
pub use domain::model::preview::{Preview, PreviewId};
pub use domain::model::preview_pick::PreviewPick;
pub use domain::model::preview_rect::PreviewRect;
#[cfg(any(test, feature = "test-support"))]
pub use domain::model::run::RunId;
pub use domain::types::annotation_target::AnnotationTarget;
pub use domain::types::folder_listing::FolderListing;
pub use domain::types::message_delivery::MessageDelivery;
pub use domain::types::pick_mode::PickMode;
pub use domain::types::preview_key::PreviewKey;
pub use domain::types::preview_navigation::PreviewNavigation;
pub use domain::types::preview_spec::PreviewSpec;
pub use domain::types::run_error::RunError;
pub use domain::types::run_launch::RunLaunch;
pub use domain::types::snapshot_area::SnapshotArea;
pub use domain::types::terminal_ref::TerminalRef;
pub use presentation::commands::attach_run_output::attach_run_output;
pub use presentation::commands::capture_preview::capture_preview;
pub use presentation::commands::close_preview::close_preview;
pub use presentation::commands::delete_run_configuration::delete_run_configuration;
pub use presentation::commands::forget_run::forget_run;
pub use presentation::commands::list_run_configurations::list_run_configurations;
pub use presentation::commands::list_runs::list_runs;
pub use presentation::commands::navigate_preview::navigate_preview;
pub use presentation::commands::open_preview::open_preview;
pub use presentation::commands::read_preview_snapshot::read_preview_snapshot;
pub use presentation::commands::restart_run::restart_run;
#[cfg(any(test, feature = "test-support"))]
pub use presentation::commands::run_command_error::{RunCommandError, RunErrorKind};
pub use presentation::commands::save_run_configuration::save_run_configuration;
pub use presentation::commands::send_preview_annotations::send_preview_annotations;
pub use presentation::commands::set_preview_bounds::set_preview_bounds;
pub use presentation::commands::set_preview_visible::set_preview_visible;
pub use presentation::commands::start_preview_picking::start_preview_picking;
pub use presentation::commands::start_run::start_run;
pub use presentation::commands::stop_all_runs::stop_all_runs;
pub use presentation::commands::stop_preview_picking::stop_preview_picking;
pub use presentation::commands::stop_run::stop_run;
pub use presentation::commands::suspend_previews::suspend_previews;
