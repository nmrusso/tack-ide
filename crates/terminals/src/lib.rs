//! Terminal module (TECHNICAL.md §3.5): runs processes in PTYs — spawn, input, resize, kill —
//! streams their raw output to the UI over a `tauri::ipc::Channel<TerminalBytes>` (raw bytes, not
//! a domain event) and publishes `TerminalExited` when a process ends.
//!
//! - Every terminal belongs to a session (the kernel's `shared::SessionId`); the process gets
//!   `TACK_SESSION_ID` and `TERM=xterm-256color`.
//! - Handlers are synchronous: PTY calls are blocking syscalls (spawn) or only enqueue/ioctl
//!   (write, resize, kill). Write and resize are sync Tauri commands, so they run in the order
//!   the UI sent them; spawn runs on a blocking thread.
//! - The PTY is read and written on dedicated threads, never on the async runtime. Output is
//!   read into a fixed buffer and handed to the UI channel one chunk at a time.
//! - A Tauri channel only queues, so the page says what it has taken (the app's
//!   `acknowledge_output`) and the reader thread waits while more than `UNREAD_OUTPUT_LIMIT` is
//!   unread (`shared::OutputFlow`, one per channel): the process then blocks on its own writes.
//!   The wait ends when the page takes something, the process ends (`TerminalOutput::process_ended`:
//!   its last output still goes, before the exit) or the page is gone (`shared::OutputFlows`).
//! - Killing a terminal ends its whole process session (the shell and every job it started):
//!   hang-up, then `SIGKILL` after a grace period. A shell that exits by itself takes its
//!   leftover jobs with it. `KillAllTerminalsHandler` ends every terminal and waits; the
//!   composition root runs it when the app exits.
//!
//! - A terminal runs the user's shell (the one chosen in Settings when set, read at each spawn:
//!   port `ShellPreference`, on the Settings module in `wiring`), or a given program with its
//!   args and extra env (`TerminalLaunch`, set by other modules through `StartTerminalCommand`;
//!   the UI's `SpawnTerminalCommand` cannot).
//!   Processes start from the environment given to `wiring` (the user's login-shell
//!   environment in the app).
//!
//! - Output activity: each terminal's output is counted (bytes only, never parsed) on its way to
//!   the UI (one held back by the page counts as printing); `CountTerminalOutput` reads the count (Sessions polls it to tell a working CLI
//!   from a quiet one).
//! - Working folder: `FindTerminalDirectory` tells where a terminal's process works now
//!   (`/proc/<pid>/cwd` of its session leader; Sessions follows Codex into worktrees with it).
//! - Processes: `FindTerminalProcess` names a terminal's process (its session leader's pid) and
//!   `ListTerminalProcesses` every running terminal's (Resources measures their process trees).
//!
//! Contract: the events, ports, commands, the queries, views, domain types the ports name, the
//! Tauri commands, the bytes their channels carry (`TerminalBytes`, for the modules that stream a
//! terminal of their own) and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::kill_all_terminals_command::KillAllTerminalsCommand;
pub use application::commands::kill_terminal_command::KillTerminalCommand;
pub use application::commands::resize_terminal_command::ResizeTerminalCommand;
pub use application::commands::spawn_terminal_command::SpawnTerminalCommand;
pub use application::commands::start_terminal_command::StartTerminalCommand;
pub use application::commands::write_terminal_command::WriteTerminalCommand;
pub use application::mappers::terminal_process_view::TerminalProcessView;
pub use application::mappers::terminal_status_view::TerminalStatusView;
pub use application::mappers::terminal_view::TerminalView;
pub use application::ports::pty_exit_listener::PtyExitListener;
pub use application::ports::pty_host::PtyHost;
pub use application::ports::shell_preference::ShellPreference;
pub use application::ports::terminal_output::{TerminalOutput, UNREAD_OUTPUT_LIMIT};
pub use application::queries::count_terminal_output_query::CountTerminalOutputQuery;
pub use application::queries::find_terminal_directory_query::FindTerminalDirectoryQuery;
pub use application::queries::find_terminal_process_query::FindTerminalProcessQuery;
pub use application::queries::list_terminal_processes_query::ListTerminalProcessesQuery;
pub use domain::events::terminal_exited::TerminalExited;
pub use domain::model::terminal::{Terminal, TerminalId};
pub use domain::model::terminal_size::TerminalSize;
pub use domain::model::working_directory::WorkingDirectory;
pub use domain::types::terminal_error::TerminalError;
pub use domain::types::terminal_launch::TerminalLaunch;
pub use domain::types::terminal_status::TerminalStatus;
pub use presentation::commands::kill_terminal::kill_terminal;
pub use presentation::commands::resize_terminal::resize_terminal;
pub use presentation::commands::spawn_terminal::spawn_terminal;
pub use presentation::commands::terminal_bytes::TerminalBytes;
pub use presentation::commands::terminal_command_error::{TerminalCommandError, TerminalErrorKind};
pub use presentation::commands::write_terminal::write_terminal;
