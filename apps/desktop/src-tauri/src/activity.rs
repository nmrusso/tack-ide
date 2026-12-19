//! The activity pipeline (TECHNICAL.md §3.5 Provider, Status), owned here because it spans the
//! app process: the Provider module's `HookListener` on the app's hook socket, the bus it
//! publishes `ActivityReported` on, and the `ActivityHook` new sessions are planned with
//! (`tack-hook`, found next to the app's executable — where the bundles put it: `/usr/bin` in the
//! `.deb` and the AppImage, `Contents/MacOS` in the macOS `.app` — and, in debug builds, in the
//! workspace's cargo target dir).
//!
//! Started before the providers are wired, stopped when the app exits (`shutdown`). Without the
//! program or the socket, the app runs on without hooks (logged). Its `decisions()` answer the
//! `PermissionRequest` hooks that wait for the app (the Inbox module).
//!
//! Claude's hook settings reach it through a file of this run (`hooks/claude-<pid>.json` in the
//! app's data folder, written before each Claude launch), not as JSON on its command line: on
//! Windows npm's `claude.cmd` runs through `cmd.exe`, which a `"` in an argument would derail
//! (the PTY refuses such a start). The run removes its file when it stops; one a run that ended
//! without stopping left is removed by the next start.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use providers::wiring::{
    HookListener, activity_source, default_hook_socket_path, no_hook_decisions,
};
use providers::{ActivityHook, ActivityReported, ActivitySource, HookDecisions};
use shared::{BroadcastEventBus, Clock, EventBus};

/// Tauri managed state: the running pipeline.
pub struct Activity {
    events: Arc<dyn EventBus<ActivityReported>>,
    listener: Option<HookListener>,
    hook: Option<ActivityHook>,
    /// This run's file of Claude's hook settings, removed when it stops.
    settings_file: Option<PathBuf>,
}

impl Activity {
    /// The program Claude hooks run (`tack-hook.exe` on Windows).
    pub const HOOK_PROGRAM: &'static str = if cfg!(windows) {
        "tack-hook.exe"
    } else {
        "tack-hook"
    };
    /// Reports buffered per subscriber: parallel subagents fire bursts of hooks, and a
    /// subscriber that falls behind loses reports (sessions and subagents then resync).
    pub const CAPACITY: usize = 4096;
    /// The folder of the app's data folder the hook settings files are in.
    pub const HOOKS_DIR: &'static str = "hooks";

    /// Production: the default socket, `tack-hook` next to this executable (or, in debug
    /// builds, in the cargo target dir).
    pub fn start(clock: Arc<dyn Clock>) -> Self {
        let dev_target = dev_target_dir();
        let program = std::env::current_exe()
            .ok()
            .and_then(|exe| hook_program_for(&exe, dev_target.as_deref()));
        let activity = Self::start_with(
            default_hook_socket_path(),
            program,
            clock,
            Arc::new(BroadcastEventBus::<ActivityReported>::new(Self::CAPACITY)),
        );
        match dirs::data_dir() {
            Some(data_dir) => activity
                .with_hook_settings_in(&storage::app_data_dir_in(&data_dir).join(Self::HOOKS_DIR)),
            None => activity,
        }
    }

    /// Claude's hook settings go through this run's file in `folder` (`claude-<pid>.json`),
    /// removed by `stop`. The files of runs that are gone are removed now.
    #[must_use]
    pub fn with_hook_settings_in(mut self, folder: &Path) -> Self {
        remove_files_of_ended_runs(folder);
        let file = folder.join(settings_file_name(std::process::id()));
        self.hook = self.hook.take().and_then(|hook| {
            hook.with_settings_file(file.clone())
                .inspect_err(|error| tracing::warn!(%error, "no activity hook"))
                .ok()
        });
        self.settings_file = self.hook.is_some().then_some(file);
        self
    }

    /// Listens on `socket_path` when `program` exists; publishes on `events`.
    pub fn start_with(
        socket_path: PathBuf,
        program: Option<PathBuf>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ActivityReported>>,
    ) -> Self {
        let mut activity = Self {
            events,
            listener: None,
            hook: None,
            settings_file: None,
        };
        let Some(program) = program else {
            tracing::warn!(
                "`{}` not found next to the app: session activity from hooks is off",
                Self::HOOK_PROGRAM
            );
            return activity;
        };
        match HookListener::start(socket_path.clone(), clock, activity.events.clone()) {
            Ok(listener) => {
                activity.hook = ActivityHook::new(program, listener.socket_path().to_path_buf())
                    .inspect_err(|error| tracing::warn!(%error, "no activity hook"))
                    .ok();
                activity.listener = Some(listener);
            }
            Err(error) => tracing::warn!(
                %error,
                socket = %socket_path.display(),
                "hook listener not started: session activity from hooks is off"
            ),
        }
        activity
    }

    /// What new sessions report through, when the pipeline is up.
    pub fn hook(&self) -> Option<ActivityHook> {
        self.hook.clone()
    }

    /// For consumers of the activity (session status, subagents).
    pub fn source(&self) -> Arc<dyn ActivitySource> {
        activity_source(self.events.clone())
    }

    /// Answers the hooks that wait for the app's decision (the inbox); without a listener,
    /// nothing waits.
    pub fn decisions(&self) -> Arc<dyn HookDecisions> {
        self.listener
            .as_ref()
            .map_or_else(no_hook_decisions, HookListener::decisions)
    }

    /// Stops the listener (releasing the hooks that wait for a decision) and removes its
    /// socket and this run's hook settings file. Idempotent.
    pub fn stop(&self) {
        if let Some(listener) = &self.listener {
            listener.stop();
        }
        if let Some(file) = &self.settings_file {
            match std::fs::remove_file(file) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    tracing::warn!(%error, file = %file.display(), "hook settings file left");
                }
            }
        }
    }
}

/// The hook settings file of the run with process id `pid`.
fn settings_file_name(pid: u32) -> String {
    format!("claude-{pid}.json")
}

/// Removes from `folder` the hook settings files whose run is gone (its process no longer runs).
fn remove_files_of_ended_runs(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let pid = name
            .to_str()
            .and_then(|name| name.strip_prefix("claude-"))
            .and_then(|rest| rest.strip_suffix(".json"))
            .and_then(|pid| pid.parse::<u32>().ok());
        if let Some(pid) = pid
            && pid != std::process::id()
            && !process::process_table::is_running(pid)
        {
            std::fs::remove_file(entry.path()).ok();
        }
    }
}

/// `tack-hook` in the directory of `executable`, if it is there.
pub fn hook_program_next_to(executable: &Path) -> Option<PathBuf> {
    let program = executable.parent()?.join(Activity::HOOK_PROGRAM);
    program.is_file().then_some(program)
}

/// Where the hook program is: next to `executable` (bundled: every bundle installs it beside the
/// app), else in `dev_target_dir` (a development build of the workspace).
pub fn hook_program_for(executable: &Path, dev_target_dir: Option<&Path>) -> Option<PathBuf> {
    hook_program_next_to(executable).or_else(|| {
        let program = dev_target_dir?.join(Activity::HOOK_PROGRAM);
        program.is_file().then_some(program)
    })
}

/// The cargo target dir this build came from (`$CARGO_TARGET_DIR` or the workspace's `target`,
/// at compile time), in debug builds only: a bundled app never looks outside its own folder.
pub fn dev_target_dir() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let target = match option_env!("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        // `apps/desktop/src-tauri` → the workspace root.
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target"),
    };
    Some(target.join("debug"))
}
