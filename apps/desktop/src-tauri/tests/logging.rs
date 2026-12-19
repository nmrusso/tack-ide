//! Logs go to `<data dir>/tack-ide/logs` as a rolling file, and the last lines reach it on
//! every way the app ends.
//!
//! A test binary of its own (not in `app/`): `init_in` installs the process-global logger, which
//! can be set once per process and would take every other test's log lines.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use test_support::unix::PermissionsExt;

use std::cell::RefCell;

use tack_ide_lib::app_exit::{AppExit, EndingApp};
use tack_ide_lib::legacy_data::LegacyDataError;
use tack_ide_lib::logging::{PrivateLogFiles, default_log_dir, init_in, log_dir_in, subscriber};
use test_support::scratch_dir;

#[test]
fn log_dir_is_app_folder_under_the_data_dir() {
    assert_eq!(
        log_dir_in(Path::new("/home/u/.local/share")),
        PathBuf::from("/home/u/.local/share/tack-ide/logs")
    );
}

#[test]
fn default_log_dir_ends_with_the_app_logs_folder() {
    let dir = default_log_dir().expect("a data dir on this platform");
    assert!(dir.ends_with("tack-ide/logs"), "{}", dir.display());
}

#[test]
fn events_are_written_to_a_file_in_the_log_dir() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let (subscriber, guard) = subscriber(&dir, "info").expect("logging subscriber");

    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(answer = 42, "logged to file");
        tracing::debug!("below the filter");
    });
    drop(guard); // flushes the non-blocking writer

    let contents: String = fs::read_dir(&dir)
        .expect("log dir created")
        .map(|entry| fs::read_to_string(entry.expect("entry").path()).expect("log file"))
        .collect();

    assert!(contents.contains("logged to file"), "{contents}");
    assert!(contents.contains("answer=42"), "{contents}");
    assert!(!contents.contains("below the filter"), "{contents}");
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_log_folder_and_its_file_are_private_to_the_user() {
    let scratch = scratch_dir();
    let dir = scratch.path().join("tack-ide").join("logs");

    let (_subscriber, guard) = subscriber(&dir, "info").expect("logging subscriber");

    assert_eq!(mode(&dir), 0o700);
    let files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("log dir created")
        .map(|entry| entry.expect("entry").path())
        .collect();
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(mode(&files[0]), 0o600);
    drop(guard);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_file_a_new_day_starts_is_made_private_too() {
    static DAY: AtomicU64 = AtomicU64::new(1);
    let scratch = scratch_dir();
    let mut log = PrivateLogFiles::new(io::sink(), scratch.path(), || DAY.load(Ordering::SeqCst));
    let next = scratch.path().join("next-day.log");
    fs::write(&next, "").expect("the file the rotation starts");
    fs::set_permissions(&next, fs::Permissions::from_mode(0o644)).expect("mode");

    DAY.store(2, Ordering::SeqCst);
    log.write_all(b"the first line of the day\n")
        .expect("written");

    assert_eq!(mode(&next), 0o600);
}

#[test]
fn the_last_line_is_on_disk_once_the_guard_of_the_global_logger_drops() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let guard = init_in(&dir).expect("global logger installed");

    tracing::info!("the last line before exiting");
    drop(guard);

    let contents: String = fs::read_dir(&dir)
        .expect("log dir created")
        .map(|entry| fs::read_to_string(entry.expect("entry").path()).expect("log file"))
        .collect();
    assert!(
        contents.contains("the last line before exiting"),
        "{contents}"
    );
}

#[test]
fn a_failed_setup_ends_the_run_with_a_failure_code_instead_of_exiting_the_process() {
    let exit = AppExit::default();

    exit.setup_failed(&io::Error::other("another instance holds the lock"));

    // The event loop ended normally (the exit it was asked for), yet the run failed.
    assert_eq!(exit.code(Ok(0)), ExitCode::FAILURE);
}

/// The app a failed setup ends, noting what it was asked, in order.
#[derive(Default)]
struct RecordedApp(RefCell<Vec<String>>);

impl EndingApp for RecordedApp {
    fn hide_windows(&self) {
        self.0.borrow_mut().push("windows hidden".to_owned());
    }

    fn request_exit(&self, code: i32) {
        self.0.borrow_mut().push(format!("exit {code}"));
    }

    fn tell_user_then_exit(&self, message: &str, code: i32) {
        self.0
            .borrow_mut()
            .push(format!("told the user: {message}; then exit {code}"));
    }
}

#[test]
fn a_failed_setup_hides_the_windows_before_the_app_exits_and_the_run_fails() {
    let exit = AppExit::default();
    let app = RecordedApp::default();

    exit.end_failed_setup(&app, &io::Error::other("another instance holds the lock"));

    // Its windows were created before setup: none is left looking usable while it exits.
    assert_eq!(*app.0.borrow(), ["windows hidden", "exit 1"]);
    // `run()`'s code, whatever the event loop ended with.
    assert_eq!(exit.code(Ok(1)), ExitCode::FAILURE);
    assert_eq!(exit.code(Ok(0)), ExitCode::FAILURE);
}

#[test]
fn a_failed_setup_the_user_must_act_on_is_shown_to_them_before_the_app_exits() {
    let exit = AppExit::default();
    let app = RecordedApp::default();
    let error = LegacyDataError::OldAppRunning(PathBuf::from("/d/old-app/instance.lock"));

    exit.end_failed_setup_telling_the_user(&app, &error);

    // A desktop launch has no stderr to read: the message itself is shown, and the app exits
    // with a failure once it is dismissed.
    assert_eq!(
        *app.0.borrow(),
        [
            "windows hidden".to_owned(),
            format!("told the user: {error}; then exit 1"),
        ]
    );
    assert_eq!(exit.code(Ok(1)), ExitCode::FAILURE);
}

#[test]
fn a_run_ends_with_the_event_loops_code_or_a_failure_when_it_could_not_run() {
    assert_eq!(AppExit::default().code(Ok(0)), ExitCode::SUCCESS);
    assert_eq!(AppExit::default().code(Ok(3)), ExitCode::from(3));
    assert_eq!(AppExit::default().code(Ok(-1)), ExitCode::FAILURE);
    assert_eq!(
        AppExit::default().code(Err(tauri::Error::FailedToReceiveMessage)),
        ExitCode::FAILURE
    );
}
