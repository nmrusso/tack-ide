//! Restarting the app (`restart_app`, e.g. "Restart to update") without racing itself.
//!
//! A plain relaunch starts the new process while the old one still holds the single-instance
//! socket and the instance lock, so the new one hands over to the exiting one and quits. Instead:
//!
//! 1. `restart_app` marks the relaunch as requested and asks the app to exit;
//! 2. the normal shutdown runs (`shutdown::on_run_event`: sessions saved for restore, terminals
//!    killed, database closed), and only then the new process is started with
//!    `--relaunched-from=<old pid>` (an AppImage relaunches its `.AppImage` file, so an update
//!    just installed is the one that starts);
//! 3. the new process, before the single-instance check and the instance lock, waits (bounded)
//!    for that pid to be gone (`wait_for_previous_instance`).
//!
//! An AppImage starts again from the environment its launcher was given, not from the one it made:
//! its folders would stay on every list, naming a mount that is gone.
//!
//! The marker is an argument, not an environment variable, so it never leaks into the terminals
//! and CLIs the app starts.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use process::{leave_app_image_out, process_table};

/// The argument that marks a relaunched process: `--relaunched-from=<old pid>`.
pub const RELAUNCHED_FROM: &str = "--relaunched-from=";
/// How long a relaunched process waits for the old one before going on anyway.
pub const PREVIOUS_INSTANCE_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_EVERY: Duration = Duration::from_millis(50);

/// The pid this process was relaunched from, if its arguments carry the marker.
pub fn relaunched_from(args: impl IntoIterator<Item = OsString>) -> Option<u32> {
    args.into_iter().find_map(|arg| {
        arg.to_str()?
            .strip_prefix(RELAUNCHED_FROM)?
            .parse::<u32>()
            .ok()
            .filter(|pid| *pid != 0)
    })
}

/// The new process's arguments: `args` (without the program) minus any older marker, plus the
/// marker of `old_pid`.
pub fn relaunch_args(args: &[OsString], old_pid: u32) -> Vec<OsString> {
    args.iter()
        .filter(|arg| {
            !arg.to_str()
                .is_some_and(|text| text.starts_with(RELAUNCHED_FROM))
        })
        .cloned()
        .chain([OsString::from(format!("{RELAUNCHED_FROM}{old_pid}"))])
        .collect()
}

/// What to start: the `.AppImage` file when running as one (`appimage`: `$APPIMAGE`), else this
/// executable.
pub fn relaunch_program(appimage: Option<&OsStr>, current_exe: &Path) -> PathBuf {
    match appimage {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => current_exe.to_path_buf(),
    }
}

/// Whether `program` is the executable inside `$APPDIR` (an extracted AppImage, which has no
/// `.AppImage` file to start): it needs the libraries beside it.
fn is_in_app_dir(program: &Path) -> bool {
    std::env::var_os("APPDIR").is_some_and(|app_dir| {
        let app_dir = Path::new(&app_dir);
        app_dir.is_absolute() && program.starts_with(app_dir)
    })
}

/// Waits until process `pid` is gone, polling, for at most `timeout`. `true` once it is gone (an
/// exited process its parent has not reaped yet counts: it holds nothing any more), `false` on
/// timeout. This process itself is never waited for.
pub fn wait_for_exit(pid: u32, timeout: Duration) -> bool {
    if pid == std::process::id() {
        return true;
    }
    let deadline = Instant::now() + timeout;
    loop {
        if !process_table::is_running(pid) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(POLL_EVERY);
    }
}

/// First thing on startup: a process relaunched by `restart_app` waits for the old one to be gone
/// before the single-instance check and the instance lock.
pub fn wait_for_previous_instance() {
    let Some(pid) = relaunched_from(std::env::args_os().skip(1)) else {
        return;
    };
    let started = Instant::now();
    if wait_for_exit(pid, PREVIOUS_INSTANCE_TIMEOUT) {
        tracing::info!(
            pid,
            waited_ms = started.elapsed().as_millis(),
            "relaunched: the previous instance is gone"
        );
    } else {
        tracing::warn!(
            pid,
            "relaunched: the previous instance is still running; going on"
        );
    }
}

/// Tauri managed state: what a relaunch starts, and whether one was requested.
pub struct Relaunch {
    program: PathBuf,
    args: Vec<OsString>,
    requested: AtomicBool,
}

impl Relaunch {
    /// Starts `program` with `args` (without the program itself) plus the marker.
    pub fn new(program: PathBuf, args: Vec<OsString>) -> Self {
        Self {
            program,
            args,
            requested: AtomicBool::new(false),
        }
    }

    /// This process again: its `.AppImage` or executable, with its arguments.
    pub fn of_this_process() -> Option<Self> {
        let current_exe = std::env::current_exe()
            .inspect_err(|error| tracing::warn!(%error, "restart unavailable: no executable path"))
            .ok()?;
        let program = relaunch_program(std::env::var_os("APPIMAGE").as_deref(), &current_exe);
        Some(Self::new(program, std::env::args_os().skip(1).collect()))
    }

    /// The next exit relaunches the app.
    pub fn request(&self) {
        self.requested.store(true, Ordering::SeqCst);
    }

    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }

    /// On exit, after the shutdown: starts the new process when a relaunch was requested. Its
    /// own process group (on Unix), so a signal to the old one's group does not reach it.
    pub fn start_if_requested(&self) {
        if !self.is_requested() {
            return;
        }
        let pid = std::process::id();
        let mut command = Command::new(&self.program);
        command.args(relaunch_args(&self.args, pid));
        if !is_in_app_dir(&self.program) {
            leave_app_image_out(&mut command);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        match command.spawn() {
            Ok(child) => tracing::info!(
                program = %self.program.display(),
                new_pid = child.id(),
                "relaunching"
            ),
            Err(error) => tracing::error!(
                %error,
                program = %self.program.display(),
                "cannot relaunch the app"
            ),
        }
    }
}
