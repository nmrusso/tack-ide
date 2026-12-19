//! No orphans on exit: the terminals are killed exactly once, when the event loop ends.
//!
//! - Closing the window / `AppHandle::exit` → `RunEvent::Exit` → `on_run_event` shuts every
//!   module down in the modules' order (`AppModules`), each stopping its jobs first: the
//!   projects' worktree registries stop being watched; the live sessions are saved `Interrupted`
//!   (`InterruptSessions`: still open, restorable on the next start; the exits of their killed
//!   terminals then change nothing); every terminal's process tree is killed (blocking, bounded
//!   by the PTY host's grace period); the language servers stop; the file-system watchers stop
//!   (Files roots, followed worktrees' changes, Workflows artifacts, Catalog folders, subagent
//!   transcripts); the subagent stall detection, the pull request polling and the resource
//!   sampling stop; the code assistant's running requests are cancelled (their CLIs' process
//!   groups killed). Then the hook listener stops (its socket is removed), `Exiting` is
//!   published and the database is closed.
//! - Last, when `restart_app` asked for it, the new process is started (`Relaunch`); it waits
//!   for this one to be gone before taking over. On Windows, when the user installed an update,
//!   its installer is handed back to `run` instead, which runs it once the log is closed; it
//!   starts the new version itself when a restart was asked (`AfterShutdown`).
//! - SIGTERM, SIGINT, SIGHUP do not go through `RunEvent::Exit`: `exit_on_termination_signals`
//!   catches them and only requests the exit, which then goes through the path above.
//!
//! A SIGKILL of the app cannot be caught; then the kernel hangs the PTYs up (SIGHUP to each
//! shell), which ends the shells but not jobs a shell does not forward the hang-up to.

use storage::Database;
use tauri::{AppHandle, Manager, RunEvent, Runtime};

use crate::activity::Activity;
use crate::app_modules::AppModules;
use crate::app_state::AppState;
use crate::relaunch::Relaunch;
use crate::updater::{AppUpdates, UpdateInstaller};

/// What follows the shutdown: nothing, the app started again (`restart_app`), or an update's
/// installer (Windows), which also restarts the app when that was asked: a relaunch of the old
/// executable would race the installer replacing it.
#[derive(Debug, PartialEq, Eq)]
pub enum AfterShutdown<I> {
    Nothing,
    Relaunch,
    Install { installer: I, restart: bool },
}

impl<I> AfterShutdown<I> {
    /// From the installer an update left (if any) and whether a restart was asked.
    pub fn of(installer: Option<I>, restart_requested: bool) -> Self {
        match installer {
            Some(installer) => Self::Install {
                installer,
                restart: restart_requested,
            },
            None if restart_requested => Self::Relaunch,
            None => Self::Nothing,
        }
    }
}

/// The app's run-event handler (`App::run`): on `Exit`, shuts every module down (sessions
/// interrupted, terminals killed, language servers, watchers and jobs stopped), stops the hook
/// listener, publishes that the app is exiting and closes the database. Each part is optional:
/// an app that quit before building its modules (another instance ran) has none to stop. Returns
/// the installer of an update to run once the log is closed (Windows), if there is one.
pub fn on_run_event<R: Runtime>(
    handle: &AppHandle<R>,
    event: &RunEvent,
) -> Option<UpdateInstaller> {
    if matches!(event, RunEvent::Exit) {
        AppModules::of_this_app().shutdown(handle);
        if let Some(activity) = handle.try_state::<Activity>() {
            activity.stop();
        }
        if let Some(app_state) = handle.try_state::<AppState>() {
            app_state.publish_exiting();
        }
        if let Some(database) = handle.try_state::<Database>() {
            // Checkpoints the WAL into `state.db`.
            tauri::async_runtime::block_on(database.close());
        }
        tracing::info!("exiting");
        // After everything is saved and stopped: the new process, or the update's installer, may
        // start.
        let relaunch = handle.try_state::<Relaunch>();
        let installer = handle
            .try_state::<AppUpdates>()
            .and_then(|updates| updates.take_installer());
        let restart = relaunch
            .as_ref()
            .is_some_and(|relaunch| relaunch.is_requested());
        match AfterShutdown::of(installer, restart) {
            AfterShutdown::Nothing => {}
            AfterShutdown::Relaunch => {
                if let Some(relaunch) = relaunch {
                    relaunch.start_if_requested();
                }
            }
            AfterShutdown::Install { installer, restart } => {
                tracing::info!(
                    version = installer.version(),
                    restart,
                    "the update's installer runs next"
                );
                return Some(installer.restarting(restart));
            }
        }
    }
    None
}

/// Installs the SIGTERM/SIGINT/SIGHUP handlers now and calls `request_exit` with the name of
/// the first one caught (`run()` passes `AppHandle::exit`). Cleanup is left to `on_run_event`.
#[cfg(unix)]
pub fn exit_on_termination_signals(
    request_exit: impl FnOnce(&'static str) + Send + 'static,
) -> std::io::Result<()> {
    let runtime = tauri::async_runtime::handle();
    let mut signals = {
        let _context = runtime.inner().enter();
        TerminationSignals::listen()?
    };
    runtime.spawn(async move {
        let signal = signals.recv().await;
        tracing::info!(signal, "termination signal; exiting");
        request_exit(signal);
    });
    Ok(())
}

/// The termination signals the app handles itself.
#[cfg(unix)]
pub struct TerminationSignals {
    terminate: tokio::signal::unix::Signal,
    interrupt: tokio::signal::unix::Signal,
    hang_up: tokio::signal::unix::Signal,
}

#[cfg(unix)]
impl TerminationSignals {
    /// Installs the handlers (from then on these signals no longer end the process by
    /// themselves). Must run inside the async runtime.
    pub fn listen() -> std::io::Result<Self> {
        use tokio::signal::unix::{SignalKind, signal};
        Ok(Self {
            terminate: signal(SignalKind::terminate())?,
            interrupt: signal(SignalKind::interrupt())?,
            hang_up: signal(SignalKind::hangup())?,
        })
    }

    /// Waits for the next one; returns its name.
    pub async fn recv(&mut self) -> &'static str {
        tokio::select! {
            _ = self.terminate.recv() => "SIGTERM",
            _ = self.interrupt.recv() => "SIGINT",
            _ = self.hang_up.recv() => "SIGHUP",
        }
    }
}
