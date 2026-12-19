//! `process_table` and `user_shell` against the real system: `/proc` on Linux, `libproc` on
//! macOS, Toolhelp on Windows.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use process::{BoundedCommand, account_shell, process_table};
use test_support::{TIMEOUT, eventually, scratch_dir};

/// The pids a script wrote to `file`, one per line, once it wrote `count` of them.
fn read_pids(file: &Path, count: usize) -> Vec<u32> {
    let written = || {
        fs::read_to_string(file)
            .ok()
            .map(|text| {
                text.lines()
                    .filter_map(|line| line.trim().parse().ok())
                    .collect::<Vec<u32>>()
            })
            .filter(|pids| pids.len() == count)
    };
    assert!(
        eventually(TIMEOUT, || written().is_some()),
        "no pids in {}",
        file.display()
    );
    written().expect("pids")
}

/// A shell leading a session with a background job, writing both pids to `pids` (leader first)
/// and waiting for the job.
#[cfg(unix)]
fn session_with_a_job(pids: &Path) -> (&'static str, Vec<String>) {
    let script = format!(
        "/bin/sleep 30 & echo $$ > '{0}.tmp'; echo $! >> '{0}.tmp'; mv '{0}.tmp' '{0}'; wait",
        pids.display()
    );
    ("/bin/sh", vec!["-c".to_owned(), script])
}

/// PowerShell starting a long `ping` through `cmd`, writing its own pid and cmd's to `pids`, and
/// waiting for it.
#[cfg(windows)]
fn session_with_a_job(pids: &Path) -> (&'static str, Vec<String>) {
    let pids = plain(pids);
    let script = format!(
        "$p = Start-Process -FilePath $env:ComSpec -ArgumentList '/d','/c','ping -n 30 127.0.0.1 >NUL' -NoNewWindow -PassThru; Set-Content -LiteralPath '{0}.tmp' -Value @($PID, $p.Id); Move-Item -LiteralPath '{0}.tmp' -Destination '{0}'; $p.WaitForExit()",
        pids.display()
    );
    (
        "powershell.exe",
        vec![
            "-NoProfile".to_owned(),
            "-NonInteractive".to_owned(),
            "-Command".to_owned(),
            script,
        ],
    )
}

/// A program that runs for 30 s and prints nothing.
fn long_running() -> Command {
    if cfg!(windows) {
        let mut ping = Command::new("ping");
        ping.args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null());
        ping
    } else {
        let mut sleep = Command::new("/bin/sleep");
        sleep.arg("30");
        sleep
    }
}

/// A process started in `start` that moves to `moved` and stays there for 30 s.
#[cfg(unix)]
fn moving_to(start: &Path, _moved: &Path) -> Command {
    let mut sh = Command::new("/bin/sh");
    sh.args(["-c", "cd moved && exec /bin/sleep 30"])
        .current_dir(start);
    sh
}

/// `cmd` moving to `moved` (`cd /d`, absolute: cmd takes no `\\?\` folder) and pinging there.
#[cfg(windows)]
fn moving_to(_start: &Path, moved: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd.exe");
    // cmd reads its command line as it is (`/s`: only the outer quotes go), not as the standard
    // library quotes an argument.
    cmd.raw_arg(format!(
        "/d /s /c \"cd /d \"{}\" && ping -n 30 127.0.0.1 >NUL\"",
        plain(moved).display()
    ));
    cmd
}

/// `path` without the `\\?\` of a canonical Windows path, which cmd and PowerShell do not take.
#[cfg(windows)]
fn plain(path: &Path) -> std::path::PathBuf {
    path.to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .map_or_else(|| path.to_path_buf(), std::path::PathBuf::from)
}

#[test]
fn a_session_lists_its_leader_and_what_it_started_not_other_processes() {
    let scratch = scratch_dir();
    let pids = scratch.path().join("pids");
    // A session leader with a background job, in a session of its own until its deadline.
    let (shell, args) = session_with_a_job(&pids);
    let session = thread::spawn(move || {
        BoundedCommand::in_new_session(shell, Duration::from_secs(5))
            .args(args)
            .run()
    });
    let [leader, job] = read_pids(&pids, 2)[..] else {
        unreachable!("two pids were read")
    };

    let members = process_table::session_members(leader);

    assert!(members.contains(&leader), "{members:?}");
    assert!(members.contains(&job), "{members:?}");
    assert!(!members.contains(&std::process::id()), "{members:?}");
    session.join().expect("joined").ok();
    assert!(
        eventually(TIMEOUT, || process_table::session_members(leader)
            .is_empty()),
        "the session outlived its deadline"
    );
}

#[test]
fn a_process_runs_until_it_exits_even_before_it_is_reaped() {
    assert!(process_table::is_running(std::process::id()));
    let mut child = long_running()
        .stdin(Stdio::null())
        .spawn()
        .expect("started");
    let pid = child.id();
    assert!(process_table::is_running(pid));

    child.kill().expect("killed");
    // Not reaped yet: a zombie, which does not run.
    assert!(eventually(TIMEOUT, || !process_table::is_running(pid)));

    child.wait().expect("reaped");
    assert!(!process_table::is_running(pid));
}

#[test]
fn a_process_works_in_the_folder_it_moved_to() {
    let scratch = scratch_dir();
    let moved = scratch.path().join("moved");
    fs::create_dir(&moved).expect("folder");
    let mut child = moving_to(scratch.path(), &moved)
        .stdin(Stdio::null())
        .spawn()
        .expect("started");

    // The scratch folder is canonical: the process table names real folders (`/private/var`
    // on macOS, not the `/var` link; long names, not `RUNNER~1`, on Windows).
    let found = eventually(TIMEOUT, || {
        process_table::current_directory(child.id())
            .and_then(|folder| folder.canonicalize().ok())
            .as_deref()
            == Some(moved.as_path())
    });

    child.kill().ok();
    child.wait().ok();
    assert!(found, "{:?}", process_table::current_directory(child.id()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: an account names its shell on Unix (Windows' default shell has a test of its own)"
)]
fn the_accounts_shell_is_a_program_that_exists() {
    let shell = account_shell().expect("the account names a shell");

    assert!(
        shell.is_absolute() && shell.is_file(),
        "{}",
        shell.display()
    );
}
