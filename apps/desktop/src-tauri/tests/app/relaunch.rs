//! Restarting the app (`restart_app`, e.g. to apply an update): the old process runs the normal
//! shutdown, then starts the new one marked `--relaunched-from=<old pid>`; the new one waits
//! (bounded) for the old one to be gone before the single-instance check and the instance lock,
//! so it never hands over to the process that is exiting.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use tack_ide_lib::relaunch::{
    Relaunch, relaunch_args, relaunch_program, relaunched_from, wait_for_exit,
};
use tack_ide_lib::shutdown::{AfterShutdown, on_run_event};
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use test_support::{ScratchDir, TIMEOUT, eventually, scratch_dir};

/// A scratch dir for a stand-in app; removed on drop.
struct Scratch(ScratchDir);

impl Scratch {
    fn new() -> Self {
        Self(scratch_dir())
    }

    /// A stand-in app (`test_support`'s fake program): records the arguments it was started with
    /// in `args.txt`, beside it.
    fn fake_app(&self) -> PathBuf {
        test_support::fake_program(self.0.path(), "tack-ide", "records-args")
    }

    fn recorded(&self) -> PathBuf {
        self.0.path().join("args.txt")
    }
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

// --- the marker ---

#[test]
fn a_relaunched_app_knows_the_pid_it_was_relaunched_from() {
    assert_eq!(
        relaunched_from(os(&["--verbose", "--relaunched-from=4242"])),
        Some(4242)
    );
}

#[test]
fn a_normal_launch_has_no_previous_instance() {
    assert_eq!(relaunched_from(os(&[])), None);
    assert_eq!(relaunched_from(os(&["--relaunched-from=abc"])), None);
    assert_eq!(relaunched_from(os(&["--relaunched-from="])), None);
    assert_eq!(relaunched_from(os(&["--relaunched-from=0"])), None);
}

#[test]
fn the_new_process_keeps_the_arguments_and_gets_a_fresh_marker() {
    assert_eq!(
        relaunch_args(&os(&["--flag", "--relaunched-from=11", "value"]), 22),
        os(&["--flag", "value", "--relaunched-from=22"])
    );
}

#[test]
fn an_appimage_relaunches_the_appimage_file_not_its_mounted_executable() {
    let exe = Path::new("/tmp/.mount_abc/usr/bin/tack-ide");

    assert_eq!(
        relaunch_program(Some(OsStr::new("/home/user/AI.AppImage")), exe),
        PathBuf::from("/home/user/AI.AppImage")
    );
    assert_eq!(relaunch_program(None, exe), exe);
    assert_eq!(relaunch_program(Some(OsStr::new("")), exe), exe);
}

// --- waiting for the previous process (a fake one) ---

#[test]
fn waits_until_the_previous_process_exits() {
    let mut old = Command::new("sleep").arg("0.4").spawn().expect("sleep");
    let pid = old.id();
    // Reaped as soon as it ends, as the old app's parent would.
    let reaper = thread::spawn(move || old.wait());
    let started = Instant::now();

    assert!(wait_for_exit(pid, Duration::from_secs(10)));

    assert!(
        started.elapsed() >= Duration::from_millis(300),
        "{:?}",
        started.elapsed()
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    reaper.join().expect("reaper").expect("waited");
}

#[test]
fn gives_up_after_the_timeout_when_the_previous_process_lingers() {
    let mut old = Command::new("sleep").arg("30").spawn().expect("sleep");
    let started = Instant::now();

    assert!(!wait_for_exit(old.id(), Duration::from_millis(300)));

    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
    old.kill().ok();
    old.wait().ok();
}

#[test]
fn a_previous_process_that_is_already_gone_is_not_waited_for() {
    let mut old = Command::new("true").spawn().expect("true");
    let pid = old.id();
    old.wait().expect("reaped");
    let started = Instant::now();

    assert!(wait_for_exit(pid, Duration::from_secs(10)));

    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn an_exited_process_not_yet_reaped_counts_as_gone() {
    // Its parent has not waited for it (a zombie): it holds no lock nor socket any more.
    let mut old = Command::new("true")
        .stdout(Stdio::null())
        .spawn()
        .expect("true");

    assert!(wait_for_exit(old.id(), Duration::from_secs(5)));

    old.wait().ok();
}

#[test]
fn the_process_itself_is_never_waited_for() {
    let started = Instant::now();

    assert!(wait_for_exit(std::process::id(), Duration::from_secs(10)));

    assert!(started.elapsed() < Duration::from_secs(1));
}

// --- the old process: shutdown first, then the new one ---

/// Runs an app managing `relaunch` until its window closes, with the run-event handler `run()`
/// uses; `request`: the relaunch is asked for first, as `restart_app` does.
fn close_with(relaunch: Relaunch, request: bool) {
    let app = mock_builder()
        .manage(relaunch)
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    app.run(move |handle, event| {
        if matches!(event, RunEvent::Ready) {
            if request {
                handle.state::<Relaunch>().request();
            }
            handle
                .get_webview_window("main")
                .expect("main window")
                .close()
                .expect("close requested");
        }
        on_run_event(handle, &event);
    });
}

#[test]
fn a_requested_relaunch_starts_the_new_process_marked_with_this_pid_on_exit() {
    let scratch = Scratch::new();
    let program = scratch.fake_app();

    close_with(Relaunch::new(program, os(&["--flag"])), true);

    let expected = format!("--flag\n--relaunched-from={}\n", std::process::id());
    assert!(
        eventually(TIMEOUT, || {
            fs::read_to_string(scratch.recorded()).is_ok_and(|args| args == expected)
        }),
        "recorded: {:?}",
        fs::read_to_string(scratch.recorded())
    );
}

#[test]
fn without_a_request_exiting_starts_nothing() {
    let scratch = Scratch::new();
    let relaunch = Relaunch::new(scratch.fake_app(), os(&[]));
    assert!(!relaunch.is_requested());

    close_with(relaunch, false);

    thread::sleep(Duration::from_millis(300));
    assert!(!scratch.recorded().exists());
}

#[test]
fn a_request_is_remembered() {
    let relaunch = Relaunch::new(PathBuf::from("/opt/app"), os(&[]));

    relaunch.request();

    assert!(relaunch.is_requested());
}

#[test]
fn after_a_shutdown_without_an_update_to_install_a_restart_relaunches_the_app() {
    assert_eq!(AfterShutdown::<()>::of(None, true), AfterShutdown::Relaunch);
    assert_eq!(AfterShutdown::<()>::of(None, false), AfterShutdown::Nothing);
}

#[test]
fn an_update_s_installer_runs_after_the_shutdown_and_restarts_the_app_when_asked() {
    // Windows: the installer replaces the executable a relaunch would start, so it starts the new
    // version itself; closing the app installs it for the next start.
    assert_eq!(
        AfterShutdown::of(Some("installer"), true),
        AfterShutdown::Install {
            installer: "installer",
            restart: true
        }
    );
    assert_eq!(
        AfterShutdown::of(Some("installer"), false),
        AfterShutdown::Install {
            installer: "installer",
            restart: false
        }
    );
}

// --- the AppImage's environment (S15) ---

/// Set for the copy of this test program that plays the app in an AppImage: the stand-in for the
/// `.AppImage` it relaunches.
#[cfg(target_os = "linux")]
const PLAYS_THE_APP: &str = "TACK_TEST_RELAUNCHES";

#[cfg(target_os = "linux")]
#[test]
fn a_relaunched_appimage_starts_without_the_old_mount_on_its_lists() {
    use std::os::unix::fs::PermissionsExt;

    let scratch = scratch_dir();
    let program = scratch.path().join("Tack-IDE.AppImage");
    fs::write(
        &program,
        "#!/bin/sh\nenv > \"$0.partial\"\nmv \"$0.partial\" \"$0.env\"\n",
    )
    .expect("script");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");

    let status = Command::new(std::env::current_exe().expect("this test program"))
        .args(["--exact", "relaunch::plays_the_app_in_an_appimage"])
        .env(PLAYS_THE_APP, &program)
        .env("APPIMAGE", &program)
        .env("APPDIR", "/tmp/.mount_Tack-IAbCdE")
        .env("LD_LIBRARY_PATH", "/tmp/.mount_Tack-IAbCdE/usr/lib/:")
        .env("PATH", "/tmp/.mount_Tack-IAbCdE/usr/bin/:/usr/bin:/bin")
        .status()
        .expect("started");
    assert!(status.success());

    let recorded = scratch.path().join("Tack-IDE.AppImage.env");
    assert!(eventually(TIMEOUT, || recorded.exists()), "not relaunched");
    let environment = fs::read_to_string(recorded).expect("environment");
    assert!(!environment.contains(".mount_"), "{environment}");
    assert!(
        environment.lines().any(|line| line == "PATH=/usr/bin:/bin"),
        "{environment}"
    );
}

/// Started by the test above; nothing to do in a normal run.
#[cfg(target_os = "linux")]
#[test]
fn plays_the_app_in_an_appimage() {
    let Some(program) = std::env::var_os(PLAYS_THE_APP) else {
        return;
    };
    let relaunch = Relaunch::new(PathBuf::from(program), Vec::new());
    relaunch.request();
    relaunch.start_if_requested();
}
