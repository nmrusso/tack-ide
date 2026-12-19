//! Telling a live process from a gone one.

use std::process::{Command, Stdio};

use test_support::{TIMEOUT, eventually, process_is_gone};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_running_process_is_not_gone_and_an_exited_one_is_even_before_it_is_reaped() {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "read line"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("shell starts");
    let pid = child.id();

    assert!(!process_is_gone(pid), "running");
    assert!(!process_is_gone(std::process::id()), "this test");

    drop(child.stdin.take());
    assert!(
        eventually(TIMEOUT, || process_is_gone(pid)),
        "an exited child not reaped yet (a zombie) counts as gone"
    );
    child.wait().expect("reaped");
    assert!(process_is_gone(pid), "reaped");
}
