//! The user's login-shell environment, resolved once at startup: fake shells stand in for the
//! user's `$SHELL`, so the real one never runs here.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use test_support::unix::symlink;

use tack_ide_lib::login_environment::{
    AppEnvironment, LoginEnvironment, LoginEnvironmentError, UserEnvironment,
};
use tack_ide_lib::login_shell_environment::LoginShellEnvironment;
use test_support::{ScratchDir, eventually, process_is_gone, scratch_dir};

const TIMEOUT: Duration = Duration::from_secs(3);

/// A scratch dir holding a link to one fixture shell; removed on drop.
struct FakeShell {
    dir: ScratchDir,
}

impl FakeShell {
    fn new(fixture: &str) -> Self {
        let dir = scratch_dir();
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        symlink(target, dir.path().join("shell")).expect("fixture link");
        Self { dir }
    }

    fn source(&self) -> LoginShellEnvironment {
        LoginShellEnvironment::new(self.dir.path().join("shell"), TIMEOUT)
    }
}

fn value<'a>(variables: &'a [(String, String)], key: &str) -> Option<&'a str> {
    variables
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

/// A source that always fails, to exercise the fallback.
struct Broken;

impl LoginEnvironment for Broken {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
        Err(LoginEnvironmentError::Failed("broken".to_owned()))
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn reads_the_environment_the_login_shell_sets_up_without_its_noise() {
    let shell = FakeShell::new("login_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "TACK_FAKE_LOGIN"), Some("yes"));
    assert_eq!(value(&variables, "TACK_MULTILINE"), Some("first\nsecond"));
    let path = value(&variables, "PATH").expect("PATH");
    assert!(path.starts_with("/opt/fake-login/bin:"), "{path}");
    assert!(
        variables
            .iter()
            .all(|(name, value)| !name.contains("Welcome") && !value.contains("Welcome")),
        "{variables:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn drops_what_only_describes_the_probe_shell_itself() {
    let shell = FakeShell::new("login_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    for name in ["PWD", "OLDPWD", "SHLVL", "_"] {
        assert_eq!(value(&variables, name), None, "{name} kept");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_shell_that_never_finishes_times_out_and_is_killed() {
    let shell = FakeShell::new("hanging_shell.sh");
    let started = Instant::now();

    let result = shell.source().variables();

    assert!(
        matches!(result, Err(LoginEnvironmentError::TimedOut { .. })),
        "{result:?}"
    );
    assert!(started.elapsed() < TIMEOUT + Duration::from_secs(2));
    let pid: u32 = fs::read_to_string(shell.dir.path().join("sleep.pid"))
        .expect("the fake wrote its child's pid")
        .trim()
        .parse()
        .expect("pid");
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(pid)),
        "the shell's child {pid} still runs"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_process_the_start_up_files_leave_holding_the_output_does_not_lose_the_environment() {
    let shell = FakeShell::new("holding_shell.sh");
    let started = Instant::now();

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "TACK_FAKE_LOGIN"), Some("yes"));
    assert!(
        started.elapsed() < TIMEOUT,
        "it waited for the holder: {:?}",
        started.elapsed()
    );
    let pid: u32 = fs::read_to_string(shell.dir.path().join("sleep.pid"))
        .expect("the fake wrote its holder's pid")
        .trim()
        .parse()
        .expect("pid");
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(pid)),
        "the holder {pid} still runs"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_shell_that_wants_the_terminal_the_app_was_started_from_does_not_stop() {
    let shell = FakeShell::new("terminal_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "TACK_FAKE_LOGIN"), Some("yes"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_shell_that_goes_on_after_printing_its_environment_is_killed_not_waited_for() {
    let shell = FakeShell::new("lingering_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "TACK_FAKE_LOGIN"), Some("yes"));
    let pid: u32 = fs::read_to_string(shell.dir.path().join("sleep.pid"))
        .expect("the fake wrote its child's pid")
        .trim()
        .parse()
        .expect("pid");
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(pid)),
        "the shell's child {pid} still runs"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn what_a_shell_prints_around_its_commands_is_not_taken_for_its_environment() {
    let shell = FakeShell::new("echoing_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(
        variables,
        [
            ("TACK_FAKE_LOGIN".to_owned(), "yes".to_owned()),
            ("TACK_SECOND".to_owned(), "two".to_owned()),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_slow_shell_is_waited_for_within_the_timeout() {
    let shell = FakeShell::new("slow_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "TACK_FAKE_LOGIN"), Some("yes"));
}

#[test]
fn a_failing_shell_is_an_error() {
    let shell = FakeShell::new("failing_shell.sh");

    let result = shell.source().variables();

    assert!(
        matches!(result, Err(LoginEnvironmentError::Failed(_))),
        "{result:?}"
    );
}

#[test]
fn a_shell_that_does_not_run_the_script_is_an_error() {
    let shell = FakeShell::new("silent_shell.sh");

    let result = shell.source().variables();

    assert!(
        matches!(result, Err(LoginEnvironmentError::Failed(_))),
        "{result:?}"
    );
}

#[test]
fn the_user_environment_falls_back_to_the_apps_own() {
    let environment = UserEnvironment::resolve(&Broken);

    let home = std::env::var("HOME").ok();
    assert!(home.is_some());
    assert_eq!(environment.get("HOME"), home.as_deref());
}

/// These tests run under cargo, as the app does in development.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn the_login_shell_starts_without_what_the_tool_that_started_the_app_set() {
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let shell = FakeShell::new("login_shell.sh");

    let variables = shell.source().variables().expect("resolved");

    assert_eq!(value(&variables, "CARGO_MANIFEST_DIR"), None);
    assert_eq!(
        value(&variables, "HOME"),
        std::env::var("HOME").ok().as_deref()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn the_user_environment_is_the_login_shells_when_it_resolves() {
    let shell = FakeShell::new("login_shell.sh");

    let environment = UserEnvironment::resolve(&shell.source());

    assert_eq!(environment.get("TACK_FAKE_LOGIN"), Some("yes"));
    assert!(environment.path().starts_with("/opt/fake-login/bin:"));
}

/// Windows' user environment: no login shell sets it up there.
#[test]
fn the_app_environment_is_this_processs_own_with_the_usual_folders_of_programs() {
    let environment = UserEnvironment::new(AppEnvironment.variables().expect("never fails"));

    let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    assert_eq!(environment.get(home), std::env::var(home).ok().as_deref());
    let path: Vec<PathBuf> = std::env::split_paths(environment.path()).collect();
    for folder in process::usual_bin_folders(environment.variables()) {
        assert!(
            path.contains(&folder),
            "{} is not searched",
            folder.display()
        );
    }
}
