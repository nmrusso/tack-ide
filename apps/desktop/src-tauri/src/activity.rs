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

    /// Production: the default socket, `tack-hook` next to this executable (or, in debug
    /// builds, in the cargo target dir).
    pub fn start(clock: Arc<dyn Clock>) -> Self {
        let dev_target = dev_target_dir();
        let program = std::env::current_exe()
            .ok()
            .and_then(|exe| hook_program_for(&exe, dev_target.as_deref()));
        Self::start_with(
            default_hook_socket_path(),
            program,
            clock,
            Arc::new(BroadcastEventBus::<ActivityReported>::new(Self::CAPACITY)),
        )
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
    /// socket. Idempotent.
    pub fn stop(&self) {
        if let Some(listener) = &self.listener {
            listener.stop();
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
