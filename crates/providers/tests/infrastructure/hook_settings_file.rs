//! Claude's hook settings file on the real disk (`wiring::private_hook_settings_file`).

use std::fs;

use providers::wiring::private_hook_settings_file;
use test_support::scratch_dir;
use test_support::unix::PermissionsExt;

#[test]
fn the_settings_are_written_in_a_new_folder_and_replaced_when_they_change() {
    let scratch = scratch_dir();
    let file = scratch.path().join("hooks").join("claude-1.json");
    let settings = private_hook_settings_file();

    settings.write(&file, r#"{"hooks":{}}"#).expect("written");
    assert_eq!(fs::read_to_string(&file).expect("read"), r#"{"hooks":{}}"#);

    settings
        .write(&file, r#"{"hooks":{"Stop":[]}}"#)
        .expect("replaced");
    assert_eq!(
        fs::read_to_string(&file).expect("read"),
        r#"{"hooks":{"Stop":[]}}"#
    );
    let names: Vec<_> = fs::read_dir(scratch.path().join("hooks"))
        .expect("folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(names, ["claude-1.json"], "nothing else is left there");
}

#[test]
fn the_same_settings_leave_the_file_as_it_is() {
    let scratch = scratch_dir();
    let file = scratch.path().join("claude-1.json");
    let settings = private_hook_settings_file();
    settings.write(&file, "{}").expect("written");
    let before = fs::metadata(&file)
        .expect("metadata")
        .modified()
        .expect("time");
    std::thread::sleep(std::time::Duration::from_millis(20));

    settings.write(&file, "{}").expect("written again");

    let after = fs::metadata(&file)
        .expect("metadata")
        .modified()
        .expect("time");
    assert_eq!(before, after);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn the_file_is_the_users_alone() {
    let scratch = scratch_dir();
    let file = scratch.path().join("claude-1.json");

    private_hook_settings_file()
        .write(&file, "{}")
        .expect("written");

    let mode = fs::metadata(&file).expect("metadata").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_file_that_cannot_be_written_fails_the_write() {
    let scratch = scratch_dir();
    let blocker = scratch.path().join("not-a-folder");
    fs::write(&blocker, "").expect("file");

    let failed = private_hook_settings_file().write(&blocker.join("claude-1.json"), "{}");

    assert!(
        matches!(failed, Err(providers::ProviderError::HookSettings(_))),
        "{failed:?}"
    );
}
