//! `BoundedCommand` against real processes, and `resolve_on_path` against real folders.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use test_support::unix::OsStrExt;
use test_support::unix::PermissionsExt;

use process::{
    BoundedCommand, BoundedCommandError, ResolveError, git_config_pin_variables, resolve_on_path,
    usual_bin_folders, windows_program_extensions,
};
use shared::FixedProcessEnvironment;
use test_support::{ScratchDir, eventually, fake_program_playing, process_is_gone, scratch_dir};

/// The deadline of the commands that must be killed.
const TIMEOUT: Duration = Duration::from_millis(400);

/// An executable script `name` in `dir` of `scratch` (created if needed) that prints `name`.
fn executable(scratch: &ScratchDir, dir: &str, name: &str) -> PathBuf {
    let file = scratch.write(
        &format!("{dir}/{name}"),
        format!("#!/bin/sh\necho {name}\n"),
    );
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("chmod");
    file
}

fn environment_with_path(path: &str) -> FixedProcessEnvironment {
    FixedProcessEnvironment::new(vec![("PATH".to_owned(), path.to_owned())])
}

/// A program every system has on its `PATH`.
const SYSTEM_PROGRAM: &str = if cfg!(windows) { "cmd" } else { "sh" };

/// The fake program running `steps` (`test_support::fake_program_playing("steps")`), killed
/// `timeout` after it starts.
fn steps(steps: &[&str], timeout: Duration) -> BoundedCommand {
    let mut command = BoundedCommand::new(fake_program_playing("steps"), timeout);
    command.args(steps);
    command
}

/// The step that starts a helper holding the command's output, its pid in `pid_file`.
fn holder(pid_file: &Path) -> String {
    format!("holder:{}", pid_file.display())
}

fn sh(script: &str, timeout: Duration) -> BoundedCommand {
    let mut command = BoundedCommand::new("/bin/sh", timeout);
    command.args(["-c", script]);
    command
}

fn read_pid(file: &Path) -> u32 {
    assert!(
        eventually(test_support::TIMEOUT, || fs::read_to_string(file)
            .is_ok_and(|text| text.ends_with('\n'))),
        "no pid written to {}",
        file.display()
    );
    fs::read_to_string(file)
        .expect("pid file")
        .trim()
        .parse()
        .expect("pid")
}

// --- BoundedCommand ---

#[test]
fn a_finished_command_reports_its_output_and_exit_status() {
    let output = steps(&["line:out", "err: err ", "exit:3"], TIMEOUT)
        .run()
        .expect("ran");

    assert_eq!(output.stdout, b"out\n");
    assert_eq!(output.stderr_text(), "err");
    assert!(output.exited_with(3));
    assert!(!output.status.success());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_command_past_its_deadline_is_killed_with_its_grandchild() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("sleep.pid");
    let started = Instant::now();

    let result = steps(&[&holder(&pid_file), "wait"], TIMEOUT).run();

    assert!(
        matches!(result, Err(BoundedCommandError::TimedOut(timeout)) if timeout == TIMEOUT),
        "{result:?}"
    );
    assert!(
        started.elapsed() < TIMEOUT + Duration::from_secs(2),
        "took {:?}",
        started.elapsed()
    );
    let grandchild = read_pid(&pid_file);
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_helper_that_keeps_the_output_open_after_the_command_exited_is_bounded_and_killed() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("helper.pid");
    // The helper inherits stdout, so the pipe stays open after the command exits.
    let result = steps(&[&holder(&pid_file)], TIMEOUT).run();

    assert!(
        matches!(result, Err(BoundedCommandError::TimedOut(_))),
        "{result:?}"
    );
    let helper = read_pid(&pid_file);
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(helper)),
        "the helper {helper} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn output_complete_at_its_marker_does_not_wait_for_a_helper_holding_it_open() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("helper.pid");
    let timeout = Duration::from_secs(10);
    let started = Instant::now();

    let output = steps(
        &[&holder(&pid_file), "print:env", "print:END", "print:after"],
        timeout,
    )
    .stdout_complete_at("END")
    .run()
    .expect("complete at the marker");

    assert!(
        started.elapsed() < timeout / 2,
        "waited {:?}",
        started.elapsed()
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"envEND", "cut right after the marker");
    let helper = read_pid(&pid_file);
    assert!(
        eventually(Duration::from_secs(2), || process_is_gone(helper)),
        "the helper {helper} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn output_complete_at_its_marker_leaves_a_helper_that_let_the_output_go_running() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("helper.pid");
    // As a `.bashrc` that starts a program in the background, its output sent elsewhere.
    let detached = format!("detached:{}", pid_file.display());

    let output = steps(&[&detached, "print:envEND"], Duration::from_secs(10))
        .stdout_complete_at("END")
        .run()
        .expect("complete at the marker");

    assert_eq!(output.stdout, b"envEND");
    let helper = read_pid(&pid_file);
    let killed = eventually(Duration::from_millis(500), || process_is_gone(helper));
    // The helper is the test's own to end (by its pid only).
    test_support::kill_process(helper);
    assert!(
        !killed,
        "the helper {helper} was killed with the command's group"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_command_that_goes_on_after_its_marker_is_killed_not_waited_for() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("child.pid");
    let timeout = Duration::from_secs(10);
    let started = Instant::now();

    let output = steps(&["print:envEND", &holder(&pid_file), "wait"], timeout)
        .stdout_complete_at("END")
        .run()
        .expect("complete at the marker");

    assert!(
        started.elapsed() < timeout / 2,
        "waited {:?}",
        started.elapsed()
    );
    assert_eq!(output.stdout, b"envEND");
    let child = read_pid(&pid_file);
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(child)),
        "its child {child} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the command closes its own output (`exec >&-`), which a program cannot do safely on Windows"
)]
fn a_command_that_closes_its_output_without_the_marker_and_goes_on_times_out() {
    let result = sh("printf 'no marker'; exec >&-; sleep 30", TIMEOUT)
        .stdout_complete_at("END")
        .run();

    assert!(
        matches!(result, Err(BoundedCommandError::TimedOut(_))),
        "{result:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: sessions and controlling terminals (`setsid`)"
)]
fn in_a_new_session_it_leads_its_session_and_has_no_terminal() {
    // `ps` on Linux and macOS: its group, its terminal (`?` or `??`: none), and its state,
    // where `s` marks a session leader.
    let output = BoundedCommand::in_new_session("/bin/sh", Duration::from_secs(10))
        .args(["-c", "echo $$; ps -o pgid=,tty=,stat= -p $$"])
        .run()
        .expect("ran");

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    let (pid, line) = printed.split_once('\n').expect("pid and ps");
    let fields: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(fields.first(), Some(&pid), "its own group: {line}");
    assert!(
        matches!(fields.get(1), Some(&("?" | "??"))),
        "no terminal: {line}"
    );
    assert!(
        fields.get(2).is_some_and(|state| state.contains('s')),
        "a session leader: {line}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: sessions and controlling terminals (`setsid`)"
)]
fn a_program_that_cannot_run_in_a_new_session_exits_with_127() {
    let output = BoundedCommand::in_new_session("/no/such/program", Duration::from_secs(10))
        .run()
        .expect("the session starter ran");

    assert_eq!(output.status.code(), Some(127));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: sessions and controlling terminals (`setsid`)"
)]
fn a_command_in_a_new_session_past_its_deadline_is_killed_with_its_grandchild() {
    let scratch = scratch_dir();
    let pid_file = scratch.path().join("grandchild.pid");
    let script = format!("/bin/sleep 30 & echo $! > '{}'; wait", pid_file.display());

    let result = BoundedCommand::in_new_session("/bin/sh", TIMEOUT)
        .args(["-c", &script])
        .run();

    assert!(
        matches!(result, Err(BoundedCommandError::TimedOut(_))),
        "{result:?}"
    );
    let grandchild = read_pid(&pid_file);
    assert!(
        eventually(test_support::TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}

#[test]
fn output_that_never_shows_its_marker_ends_when_it_closes() {
    let output = steps(&["print:no marker", "exit:2"], TIMEOUT)
        .stdout_complete_at("END")
        .run()
        .expect("ran");

    assert_eq!(output.stdout, b"no marker");
    assert!(output.exited_with(2));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_marker_split_across_reads_is_found() {
    let scratch = scratch_dir();
    // The helper starts after the marker and holds the output open.
    let helper = holder(&scratch.path().join("helper.pid"));

    let output = steps(
        &["print:xEN", "sleep:0.2", "print:D", &helper],
        Duration::from_secs(10),
    )
    .stdout_complete_at("END")
    .run()
    .expect("complete at the marker");

    assert_eq!(output.stdout, b"xEND");
}

#[test]
fn output_larger_than_a_pipe_buffer_does_not_block_the_command() {
    let output = steps(&["zeros:1000000"], Duration::from_secs(5))
        .run()
        .expect("ran");

    assert_eq!(output.stdout.len(), 1_000_000);
    assert!(output.status.success());
}

#[test]
fn a_missing_program_is_a_start_error_that_keeps_its_cause() {
    let result = BoundedCommand::new("/nonexistent/program", TIMEOUT).run();

    let Err(BoundedCommandError::Start(error)) = result else {
        panic!("expected a start error, got {result:?}");
    };
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn the_git_repository_overrides_are_removed() {
    let mut command = steps(&["env:GIT_DIR", "env:GIT_WORK_TREE", "env:KEPT"], TIMEOUT);
    command
        .env("GIT_DIR", "/elsewhere/.git")
        .env("GIT_WORK_TREE", "/elsewhere")
        .env("KEPT", "yes")
        .without_git_repository_overrides();

    let output = command.run().expect("ran");

    assert_eq!(
        output.stdout,
        b"GIT_DIR unset\nGIT_WORK_TREE unset\nKEPT=yes\n"
    );
}

#[test]
fn the_git_config_pins_go_after_the_config_already_in_the_environment() {
    let mut command = steps(&["git-config"], TIMEOUT);
    command
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "user.name")
        .env("GIT_CONFIG_VALUE_0", "Someone")
        .with_git_config_pins();

    let output = command.run().expect("ran");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "user.name=Someone\ncore.fsmonitor=false\nsafe.bareRepository=explicit\n"
    );
}

#[test]
fn the_git_config_pins_start_at_zero_once_the_inherited_config_is_removed() {
    let mut command = steps(&["git-config"], TIMEOUT);
    command
        .env_remove("GIT_CONFIG_COUNT")
        .with_git_config_pins();

    let output = command.run().expect("ran");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "core.fsmonitor=false\nsafe.bareRepository=explicit\n"
    );
}

#[test]
fn a_restricted_git_gets_no_hooks_no_transport_and_what_is_undone() {
    let mut command = steps(
        &[
            "git-config",
            "env:GIT_ALLOW_PROTOCOL",
            "env:GIT_NO_LAZY_FETCH",
        ],
        TIMEOUT,
    );
    command
        .env("GIT_ALLOW_PROTOCOL", "ext:file")
        .env_remove("GIT_CONFIG_COUNT")
        // A key may hold an equals sign.
        .with_restricted_git(&[("filter.a=b.clean".into(), "".into())]);

    let output = command.run().expect("ran");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "core.fsmonitor=false\nsafe.bareRepository=explicit\ncore.hooksPath=/dev/null\n\
         diff.ignoreSubmodules=dirty\nlog.showSignature=false\nfilter.a=b.clean=\n\
         GIT_ALLOW_PROTOCOL=\nGIT_NO_LAZY_FETCH=1\n"
    );
}

#[test]
fn a_replaced_environment_is_the_only_one() {
    let variables = [("ONLY".to_owned(), "this".to_owned())];
    let mut command = steps(&["env:ONLY", "env:CARGO_MANIFEST_DIR"], TIMEOUT);
    command.environment(&variables);

    assert_eq!(
        command.run().expect("ran").stdout,
        b"ONLY=this\nCARGO_MANIFEST_DIR unset\n"
    );
}

#[test]
fn an_unknown_environment_is_the_apps() {
    let mut command = steps(&["env:PATH"], TIMEOUT);
    command.environment(&[]);

    let printed = String::from_utf8_lossy(&command.run().expect("ran").stdout).into_owned();
    assert!(
        printed.starts_with("PATH=") && printed.trim_end().len() > "PATH=".len(),
        "{printed}"
    );
}

/// The login shell's environment is read with a `BoundedCommand` and handed to the user's
/// terminals: the pins must not be in it.
#[test]
fn a_command_gets_no_git_config_pins_unless_asked() {
    let mut command = steps(&["environment"], TIMEOUT);

    let output = command.run().expect("ran");

    let environment = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        !environment.contains("safe.bareRepository"),
        "{environment}"
    );
}

#[test]
fn a_git_config_count_git_would_refuse_is_taken_as_none() {
    for count in ["", "two", "-1"] {
        let variables = git_config_pin_variables(|_| Some(count.into()));

        assert!(
            variables.contains(&("GIT_CONFIG_COUNT".to_owned(), "2".into())),
            "{count:?}: {variables:?}"
        );
        assert!(
            variables.contains(&("GIT_CONFIG_KEY_0".to_owned(), "core.fsmonitor".into())),
            "{count:?}: {variables:?}"
        );
    }
}

#[test]
fn stdin_is_closed_and_the_command_runs_in_the_given_folder() {
    let scratch = scratch_dir();
    let mut command = steps(&["stdin", "pwd"], TIMEOUT);
    command.current_dir(scratch.path());

    let output = command.run().expect("ran");

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        fs::canonicalize(printed.trim()).expect("the folder it printed"),
        fs::canonicalize(scratch.path()).expect("canonical"),
        "nothing read from stdin, then the folder: {printed:?}"
    );
}

#[test]
fn discarded_stderr_is_empty() {
    let mut command = steps(&["err:noise", "line:kept"], TIMEOUT);
    command.discard_stderr();

    let output = command.run().expect("ran");

    assert_eq!(output.stdout, b"kept\n");
    assert!(output.stderr.is_empty());
}

// --- resolve_on_path ---

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_program_is_resolved_on_the_given_environments_path_in_order() {
    let scratch = scratch_dir();
    executable(&scratch, "unrelated", "other");
    let first = executable(&scratch, "first", "tool");
    executable(&scratch, "second", "tool");
    let path = format!(
        "{}:{}:{}",
        scratch.path().join("unrelated").display(),
        scratch.path().join("first").display(),
        scratch.path().join("second").display()
    );

    let resolved = resolve_on_path(Path::new("tool"), &environment_with_path(&path));

    assert_eq!(resolved, Ok(first));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn relative_entries_and_files_that_are_not_executable_are_skipped() {
    let scratch = scratch_dir();
    let plain = scratch.path().join("plain");
    fs::create_dir_all(&plain).expect("dir");
    fs::write(plain.join("tool"), "not a program").expect("file");
    let executable = executable(&scratch, "bin", "tool");
    let path = format!(
        ".:relative:{}:{}",
        plain.display(),
        scratch.path().join("bin").display()
    );

    let resolved = resolve_on_path(Path::new("tool"), &environment_with_path(&path));

    assert_eq!(resolved, Ok(executable));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_program_missing_from_the_path_is_not_found() {
    let scratch = scratch_dir();
    executable(&scratch, "bin", "other");
    let path = scratch.path().join("bin").display().to_string();

    let resolved = resolve_on_path(Path::new("tool"), &environment_with_path(&path));

    assert_eq!(resolved, Err(ResolveError::NotFound("tool".to_owned())));
}

#[test]
fn an_empty_path_finds_nothing() {
    let resolved = resolve_on_path(Path::new("sh"), &environment_with_path(""));

    assert_eq!(resolved, Err(ResolveError::NotFound("sh".to_owned())));
}

#[test]
fn an_environment_without_a_path_falls_back_to_the_apps_own_path() {
    let without = FixedProcessEnvironment::new(vec![("HOME".to_owned(), "/nowhere".to_owned())]);

    let resolved = resolve_on_path(Path::new(SYSTEM_PROGRAM), &without);

    assert!(resolved.is_ok_and(|program| program.is_absolute()));
}

#[test]
fn an_environment_with_no_variables_falls_back_to_the_apps_own_path() {
    let resolved = resolve_on_path(
        Path::new(SYSTEM_PROGRAM),
        &FixedProcessEnvironment::new(Vec::new()),
    );

    assert!(resolved.is_ok_and(|program| program.is_absolute()));
}

#[test]
fn a_program_given_as_a_path_is_used_as_is() {
    let resolved = resolve_on_path(
        Path::new("/opt/somewhere/tool"),
        &environment_with_path("/usr/bin"),
    );

    assert_eq!(resolved, Ok(PathBuf::from("/opt/somewhere/tool")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_program_that_is_not_utf8_is_rejected_explicitly() {
    let program = Path::new(OsStr::from_bytes(b"to\xffol"));

    let resolved = resolve_on_path(program, &environment_with_path("/usr/bin"));

    assert_eq!(resolved, Err(ResolveError::NotUtf8(program.to_path_buf())));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_program_path_that_is_not_utf8_is_rejected_explicitly() {
    let program = Path::new(OsStr::from_bytes(b"/opt/to\xffol"));

    let resolved = resolve_on_path(program, &environment_with_path("/usr/bin"));

    assert_eq!(resolved, Err(ResolveError::NotUtf8(program.to_path_buf())));
}

/// A file `name` in `dir` of `scratch`, of any content: on Windows its name makes it a program.
fn file_named(scratch: &ScratchDir, dir: &str, name: &str) -> PathBuf {
    scratch.write(&format!("{dir}/{name}"), "@echo off\r\n")
}

#[test]
fn the_program_extensions_of_windows_are_those_of_pathext_it_can_start_in_its_order() {
    assert_eq!(
        windows_program_extensions(Some(
            ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC;.PS1"
        )),
        [".com", ".exe", ".bat", ".cmd"]
    );
    assert_eq!(
        windows_program_extensions(Some(".CMD;.exe; .Bat ;.CMD")),
        [".cmd", ".exe", ".bat"]
    );
    assert_eq!(
        windows_program_extensions(None),
        [".com", ".exe", ".bat", ".cmd"]
    );
    assert_eq!(
        windows_program_extensions(Some(".PS1;.JS")),
        [".com", ".exe", ".bat", ".cmd"],
        "none it can start: Windows' own"
    );
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: PATHEXT and `Path`")]
fn on_windows_a_name_is_a_program_of_pathext_in_the_first_folder_never_an_extensionless_file() {
    let scratch = scratch_dir();
    // What npm puts in its global folder: a shell script, a PowerShell one and a batch file.
    file_named(&scratch, "npm", "claude");
    file_named(&scratch, "npm", "claude.ps1");
    let shim = file_named(&scratch, "npm", "claude.cmd");
    file_named(&scratch, "later", "claude.exe");
    let search = std::env::join_paths([scratch.path().join("npm"), scratch.path().join("later")])
        .expect("a search path")
        .into_string()
        .expect("UTF-8");
    // `Path`, as Windows spells it.
    let environment = FixedProcessEnvironment::new(vec![
        ("Path".to_owned(), search),
        (
            "PATHEXT".to_owned(),
            ".COM;.EXE;.BAT;.CMD;.VBS;.JS;.PS1".to_owned(),
        ),
    ]);

    assert_eq!(
        resolve_on_path(Path::new("claude"), &environment),
        Ok(shim.clone())
    );
    assert_eq!(
        resolve_on_path(Path::new("claude.cmd"), &environment),
        Ok(shim)
    );
    assert_eq!(
        resolve_on_path(Path::new("claude.ps1"), &environment),
        Err(ResolveError::NotFound("claude.ps1".to_owned())),
        "a PowerShell script is not a program the app starts"
    );
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: PATHEXT")]
fn on_windows_an_executable_comes_before_a_batch_file_of_the_same_folder() {
    let scratch = scratch_dir();
    file_named(&scratch, "bin", "codex.cmd");
    let native = file_named(&scratch, "bin", "codex.exe");
    let path = scratch.path().join("bin").display().to_string();

    let resolved = resolve_on_path(Path::new("codex"), &environment_with_path(&path));

    assert_eq!(resolved, Ok(native));
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows only: a fake program installed as `claude.exe`"
)]
fn on_windows_a_fake_program_is_found_by_its_bare_name_and_runs() {
    let scratch = scratch_dir();
    let installed =
        test_support::fake_program(&scratch.path().join("bin"), "claude", "claude-version");
    let path = scratch.path().join("bin").display().to_string();

    let resolved =
        resolve_on_path(Path::new("claude"), &environment_with_path(&path)).expect("found");
    let output = BoundedCommand::new(&resolved, TIMEOUT).run().expect("ran");

    assert_eq!(resolved, installed);
    assert_eq!(output.stdout, b"2.1.346 (Claude Code)\n");
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: batch files run through cmd.exe")]
fn on_windows_a_batch_file_gets_an_argument_cmd_would_run_as_text() {
    let scratch = scratch_dir();
    // `cmd.exe` takes no `\\?\` path (what a canonical scratch folder is on Windows).
    let folder = PathBuf::from(
        scratch
            .path()
            .display()
            .to_string()
            .trim_start_matches(r"\\?\"),
    );
    let marker = folder.join("injected");
    scratch.write("bin/echoes.cmd", "@echo off\r\necho %*\r\n");
    let shim = folder.join("bin").join("echoes.cmd");
    let argument = format!("a & echo x > \"{}\"", marker.display());

    let output = BoundedCommand::new(&shim, TIMEOUT)
        .arg(&argument)
        .run()
        .expect("ran");

    assert!(output.status.success(), "{output:?}");
    assert!(!marker.exists(), "cmd.exe ran what the argument held");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("echo x"),
        "{output:?}"
    );
}

// --- usual_bin_folders ---

fn home_variable(home: &ScratchDir) -> (String, String) {
    ("HOME".to_owned(), home.path().display().to_string())
}

/// The folders of `usual_bin_folders` in `home` (the system's are checked on their own).
fn in_home(home: &ScratchDir, environment: &[(String, String)]) -> Vec<PathBuf> {
    usual_bin_folders(environment)
        .into_iter()
        .filter(|folder| folder.starts_with(home.path()))
        .collect()
}

/// The folders of `usual_bin_folders` outside any home: the system's package managers'.
fn system_folders(environment: &[(String, String)]) -> Vec<PathBuf> {
    usual_bin_folders(environment)
        .into_iter()
        .filter(|folder| {
            SYSTEM_FOLDERS
                .iter()
                .any(|system| folder == Path::new(system))
        })
        .collect()
}

const SYSTEM_FOLDERS: [&str; 3] = ["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_usual_bin_folders_are_the_ones_that_exist_in_the_users_home() {
    let home = scratch_dir();
    executable(&home, ".local/bin", "claude");
    executable(&home, ".bun/bin", "bun");
    home.write(".cargo/bin", "a file, not a folder");

    assert_eq!(
        in_home(&home, &[home_variable(&home)]),
        [home.path().join(".local/bin"), home.path().join(".bun/bin")]
    );
    assert_eq!(
        usual_bin_folders(&[]),
        system_folders(&[]),
        "no home, no folder of the user's"
    );
}

/// An app opened from Finder or the Dock has `/usr/bin:/bin:/usr/sbin:/sbin` only: Homebrew's
/// folders (Apple silicon and Intel) come after the user's, when they exist.
#[cfg(target_os = "macos")]
#[test]
fn on_macos_homebrews_folders_that_exist_come_after_the_users() {
    let home = scratch_dir();
    executable(&home, ".local/bin", "claude");
    let existing: Vec<PathBuf> = SYSTEM_FOLDERS
        .iter()
        .map(PathBuf::from)
        .filter(|folder| folder.is_dir())
        .collect();
    assert!(!existing.is_empty(), "a macOS runner has Homebrew");

    let mut expected = vec![home.path().join(".local/bin")];
    expected.extend(existing);
    assert_eq!(usual_bin_folders(&[home_variable(&home)]), expected);
}

/// On Linux the system's package managers install where every `PATH` already looks.
#[cfg(target_os = "linux")]
#[test]
fn on_linux_no_folder_outside_the_home_is_added() {
    assert!(usual_bin_folders(&[]).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_tool_installed_elsewhere_is_looked_for_where_its_variable_says() {
    let home = scratch_dir();
    executable(&home, "tools/bun/bin", "codex");
    executable(&home, ".bun/bin", "codex");
    let elsewhere = home.path().join("tools/bun");

    assert_eq!(
        in_home(
            &home,
            &[
                home_variable(&home),
                ("BUN_INSTALL".to_owned(), elsewhere.display().to_string()),
            ]
        ),
        [elsewhere.join("bin")]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn nvms_folder_is_the_one_of_its_default_version() {
    let home = scratch_dir();
    for version in ["v9.0.0", "v22.9.1", "v22.10.0", "v24.1.0"] {
        executable(&home, &format!(".nvm/versions/node/{version}/bin"), "codex");
    }
    home.write(".nvm/alias/lts/jod", "v22.10.0\n");
    home.write(".nvm/alias/lts/*", "lts/jod\n");
    let found = || in_home(&home, &[home_variable(&home)]);
    let bin_of = |version: &str| {
        vec![
            home.path()
                .join(".nvm/versions/node")
                .join(version)
                .join("bin"),
        ]
    };

    assert_eq!(found(), bin_of("v24.1.0"), "no default: the newest");
    for (default, version) in [
        ("22\n", "v22.10.0"),
        ("v22.9.1\n", "v22.9.1"),
        ("lts/*\n", "v22.10.0"),
        ("node\n", "v24.1.0"),
        // Named, but not installed.
        ("18\n", "v24.1.0"),
        // It names itself.
        ("default\n", "v24.1.0"),
    ] {
        home.write(".nvm/alias/default", default);
        assert_eq!(found(), bin_of(version), "{default:?}");
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: known folders")]
fn on_windows_the_usual_folders_are_claude_codes_and_npms_then_the_package_managers() {
    let profile = scratch_dir();
    let local = profile.folder(".local/bin");
    let roaming = profile.folder("AppData/Roaming");
    let npm = profile.folder("AppData/Roaming/npm");
    let local_app_data = profile.folder("AppData/Local");
    let pnpm = profile.folder("AppData/Local/pnpm");
    let environment = vec![
        (
            "USERPROFILE".to_owned(),
            profile.path().display().to_string(),
        ),
        ("APPDATA".to_owned(), roaming.display().to_string()),
        (
            "LOCALAPPDATA".to_owned(),
            local_app_data.display().to_string(),
        ),
    ];

    let folders: Vec<PathBuf> = usual_bin_folders(&environment)
        .into_iter()
        .filter(|folder| folder.starts_with(profile.path()))
        .collect();

    assert_eq!(folders, [local, npm, pnpm]);
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: PowerShell")]
fn on_windows_the_users_shell_is_powershell() {
    // The runners have both: PowerShell 7 (`pwsh`) on the PATH comes first.
    let shell = process::user_shell().expect("a shell");

    let name = shell
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_ascii_lowercase);
    assert!(
        matches!(name.as_deref(), Some("pwsh.exe" | "powershell.exe")),
        "{}",
        shell.display()
    );
    assert!(
        shell.is_absolute() && shell.is_file(),
        "{}",
        shell.display()
    );
}
