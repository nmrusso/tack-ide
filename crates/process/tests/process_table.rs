//! `process_table` and `user_shell` against the real system: `/proc` on Linux, `libproc` on
//! macOS.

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

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_session_lists_its_leader_and_what_it_started_not_other_processes() {
    let scratch = scratch_dir();
    let pids = scratch.path().join("pids");
    // A session leader with a background job, in a session of its own until its deadline.
    let script = format!(
        "/bin/sleep 30 & echo $$ > '{0}.tmp'; echo $! >> '{0}.tmp'; mv '{0}.tmp' '{0}'; wait",
        pids.display()
    );
    let session = thread::spawn(move || {
        BoundedCommand::in_new_session("/bin/sh", Duration::from_secs(5))
            .args(["-c", &script])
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
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_process_runs_until_it_exits_even_before_it_is_reaped() {
    assert!(process_table::is_running(std::process::id()));
    let mut child = Command::new("/bin/sleep")
        .arg("30")
        .stdin(Stdio::null())
        .spawn()
        .expect("sleep");
    let pid = child.id();
    assert!(process_table::is_running(pid));

    child.kill().expect("killed");
    // Not reaped yet: a zombie, which does not run.
    assert!(eventually(TIMEOUT, || !process_table::is_running(pid)));

    child.wait().expect("reaped");
    assert!(!process_table::is_running(pid));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn a_process_works_in_the_folder_it_moved_to() {
    let scratch = scratch_dir();
    let moved = scratch.path().join("moved");
    fs::create_dir(&moved).expect("folder");
    let mut child = Command::new("/bin/sh")
        .args(["-c", "cd moved && exec /bin/sleep 30"])
        .current_dir(scratch.path())
        .stdin(Stdio::null())
        .spawn()
        .expect("sh");

    // The scratch folder is canonical: the process table names real folders (`/private/var`
    // on macOS, not the `/var` link).
    let found = eventually(TIMEOUT, || {
        process_table::current_directory(child.id()).as_deref() == Some(moved.as_path())
    });

    child.kill().ok();
    child.wait().ok();
    assert!(found, "{:?}", process_table::current_directory(child.id()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn the_accounts_shell_is_a_program_that_exists() {
    let shell = account_shell().expect("the account names a shell");

    assert!(
        shell.is_absolute() && shell.is_file(),
        "{}",
        shell.display()
    );
}
