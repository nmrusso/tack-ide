//! Telling a live process from a gone one.

use std::process::{Command, Stdio};

use test_support::{TIMEOUT, eventually, fake_program_playing, process_is_gone};

#[test]
fn a_running_process_is_not_gone_and_an_exited_one_is_even_before_it_is_reaped() {
    let mut child = Command::new(fake_program_playing("reads-line"))
        .stdin(Stdio::piped())
        .spawn()
        .expect("the fake starts");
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

#[test]
fn a_fake_program_plays_the_role_it_is_installed_with_found_by_its_name() {
    let bin = test_support::scratch_dir();
    let installed = test_support::fake_program(bin.path(), "claude", "claude-version");

    let output = Command::new(&installed).output().expect("the fake runs");

    assert_eq!(
        installed.file_name().and_then(|name| name.to_str()),
        Some(test_support::program_file_name("claude").as_str())
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2.1.346 (Claude Code)\n"
    );
}
