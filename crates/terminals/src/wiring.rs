//! Builds the Terminal module: the in-memory terminal repository, the PTY host, the exit
//! recorder, the module's bus (`exits`) and every handler. The composition root manages
//! `TerminalHandlers` as Tauri state, registers `ui_events()` and calls `forward_events_to_ui`
//! once the app is set up; other modules subscribe to `exits()`.
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), terminals
//! can also run real PTYs with a given shell in the app's own environment
//! (`TerminalHandlers::with_shell`).

use std::sync::Arc;

use settings::wiring::SettingsHandlers;
use shared::{BroadcastEventBus, EventBus, ProcessEnvironment, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::kill_all_terminals_command::KillAllTerminalsCommand;
use crate::application::handlers::count_terminal_output_handler::CountTerminalOutputHandler;
use crate::application::handlers::find_terminal_directory_handler::FindTerminalDirectoryHandler;
use crate::application::handlers::find_terminal_process_handler::FindTerminalProcessHandler;
use crate::application::handlers::kill_all_terminals_handler::KillAllTerminalsHandler;
use crate::application::handlers::kill_terminal_handler::KillTerminalHandler;
use crate::application::handlers::list_terminal_processes_handler::ListTerminalProcessesHandler;
use crate::application::handlers::resize_terminal_handler::ResizeTerminalHandler;
use crate::application::handlers::start_terminal_handler::StartTerminalHandler;
use crate::application::handlers::write_terminal_handler::WriteTerminalHandler;
use crate::application::ports::pty_host::PtyHost;
use crate::application::ports::shell_preference::ShellPreference;
use crate::application::services::exited_terminals::ExitedTerminals;
use crate::application::services::terminal_exit_recorder::TerminalExitRecorder;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::application::services::terminal_output_counters::TerminalOutputCounters;
use crate::domain::events::terminal_exited::TerminalExited;
use crate::infrastructure::repositories::in_memory_terminal_repository::InMemoryTerminalRepository;
use crate::infrastructure::services::module_shell_preference::ModuleShellPreference;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_shell_preference::NoShellPreference;
use crate::infrastructure::services::portable_pty_host::PortablePtyHost;
use crate::presentation::gateways::terminal_exited_event::TerminalExitedEvent;
use crate::presentation::gateways::terminal_exited_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands, the app's exit) and
/// from other modules' adapters (Sessions starts and stops its terminals through them). Clones
/// share the same terminals.
#[derive(Clone)]
pub struct TerminalHandlers {
    pub start_terminal: StartTerminalHandler,
    pub write_terminal: WriteTerminalHandler,
    pub resize_terminal: ResizeTerminalHandler,
    pub kill_terminal: KillTerminalHandler,
    pub kill_all_terminals: KillAllTerminalsHandler,
    pub count_terminal_output: CountTerminalOutputHandler,
    /// The folder a terminal's process works in now (Sessions follows Codex with it).
    pub find_terminal_directory: FindTerminalDirectoryHandler,
    /// The pid of a terminal's process (Sessions names its sessions' processes with it).
    pub find_terminal_process: FindTerminalProcessHandler,
    /// The running terminals' processes (Resources measures them).
    pub list_terminal_processes: ListTerminalProcessesHandler,
    exits: Arc<dyn EventBus<TerminalExited>>,
}

/// Every port of the module: what runs the PTYs, the shell plain terminals run and where
/// `TerminalExited` is published (`TerminalHandlers::new` passes the real ones and the module's
/// own bus; the tests pass fakes).
pub struct TerminalPorts {
    pub pty_host: Arc<dyn PtyHost>,
    pub shell: Arc<dyn ShellPreference>,
    pub exits: Arc<dyn EventBus<TerminalExited>>,
}

impl TerminalHandlers {
    /// Production: real PTYs, every process starting from `environment` as it is when the
    /// process starts (the user's login-shell environment, resolved after startup). Plain
    /// terminals run the shell of Settings → General when set (read at each spawn), the user's
    /// `$SHELL` otherwise (`/bin/sh` when unset; on Windows PowerShell 7, else Windows
    /// PowerShell, else `cmd.exe`). Exits are published on the module's own bus
    /// (`exits()`).
    pub fn new(environment: Arc<dyn ProcessEnvironment>, settings: &SettingsHandlers) -> Self {
        let host = PortablePtyHost::new(PortablePtyHost::user_shell())
            .with_process_environment(environment);
        Self::build(TerminalPorts {
            pty_host: Arc::new(host),
            shell: settings_shell(settings),
            exits: exits_bus(),
        })
    }

    /// Real PTYs running `shell` as the default shell, in the app's own environment; no shell
    /// chosen in Settings.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_shell(shell: impl Into<String>) -> Self {
        Self::build(TerminalPorts {
            pty_host: Arc::new(PortablePtyHost::new(shell)),
            shell: Arc::new(NoShellPreference),
            exits: exits_bus(),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: TerminalPorts) -> Self {
        let TerminalPorts {
            pty_host,
            shell,
            exits,
        } = ports;
        let repository = Arc::new(InMemoryTerminalRepository::default());
        let counters = Arc::new(TerminalOutputCounters::default());
        let exited = Arc::new(ExitedTerminals::default());
        let recorder = Arc::new(TerminalExitRecorder::new(
            repository.clone(),
            counters.clone(),
            exited.clone(),
            exits.clone(),
        ));
        let lookup = Arc::new(TerminalLookup::new(repository.clone(), exited));
        let list_terminal_processes =
            ListTerminalProcessesHandler::new(repository.clone(), pty_host.clone());
        Self {
            start_terminal: StartTerminalHandler::new(
                repository,
                pty_host.clone(),
                recorder,
                counters.clone(),
                shell,
            ),
            write_terminal: WriteTerminalHandler::new(lookup.clone(), pty_host.clone()),
            resize_terminal: ResizeTerminalHandler::new(lookup.clone(), pty_host.clone()),
            kill_terminal: KillTerminalHandler::new(lookup.clone(), pty_host.clone()),
            kill_all_terminals: KillAllTerminalsHandler::new(pty_host.clone()),
            count_terminal_output: CountTerminalOutputHandler::new(counters),
            find_terminal_process: FindTerminalProcessHandler::new(
                lookup.clone(),
                pty_host.clone(),
            ),
            find_terminal_directory: FindTerminalDirectoryHandler::new(lookup, pty_host),
            list_terminal_processes,
            exits,
        }
    }

    /// Where `TerminalExited` is published (subscribe to follow the terminals' exits).
    pub fn exits(&self) -> &dyn EventBus<TerminalExited> {
        self.exits.as_ref()
    }

    /// The app's exit: every terminal's process tree ends; returns once they are gone (bounded
    /// by the PTY host's grace period). Blocking.
    pub fn shutdown(&self) {
        self.kill_all_terminals.handle(KillAllTerminalsCommand);
    }
}

/// The shell of Settings → General (`ShellPreference` on the Settings module's `ReadSettings`,
/// read at each spawn; settings that cannot be read leave the user's `$SHELL`).
pub fn settings_shell(settings: &SettingsHandlers) -> Arc<dyn ShellPreference> {
    Arc::new(ModuleShellPreference::new(settings.clone()))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![TerminalExitedEvent]
}

/// Forwards `TerminalExited` from the module's bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &TerminalHandlers,
) -> Result<(), SharedError> {
    terminal_exited_gateway::start(app.clone(), handlers.exits.subscribe())
}

/// The module's bus of terminal exits.
fn exits_bus() -> Arc<dyn EventBus<TerminalExited>> {
    Arc::new(BroadcastEventBus::<TerminalExited>::default())
}
