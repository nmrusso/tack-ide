//! The previews' host: how native keys are named for the app's shortcut registry, and where the
//! previews' files live.

use std::fs;
use std::path::Path;
use test_support::unix::PermissionsExt;

use tack_ide_lib::preview_host::{key_name, preview_files_dir_in};
use test_support::scratch_dir;

#[test]
fn printable_keys_are_their_character() {
    assert_eq!(key_name("K", Some('K')), "K");
    assert_eq!(key_name("1", Some('1')), "1");
    assert_eq!(key_name("exclam", Some('!')), "!");
}

#[test]
fn named_keys_are_named_as_the_browser_names_them() {
    assert_eq!(key_name("ISO_Left_Tab", None), "Tab");
    assert_eq!(key_name("Tab", Some('\t')), "Tab");
    assert_eq!(key_name("Return", Some('\r')), "Enter");
    assert_eq!(key_name("Left", None), "ArrowLeft");
    assert_eq!(key_name("Page_Down", None), "PageDown");
    assert_eq!(key_name("F5", None), "F5");
    assert_eq!(key_name("Escape", Some('\u{1b}')), "Escape");
}

#[test]
fn the_previews_files_live_in_the_apps_data_folder() {
    let temp = scratch_dir();

    assert_eq!(
        preview_files_dir_in(Some(Path::new("/home/u/.local/share")), temp.path())
            .expect("a folder"),
        Path::new("/home/u/.local/share/tack-ide/preview")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn without_a_data_dir_the_previews_never_use_a_folder_another_user_could_have_made() {
    let temp = scratch_dir();

    let first = preview_files_dir_in(None, temp.path()).expect("a folder");
    let second = preview_files_dir_in(None, temp.path()).expect("another folder");

    assert_ne!(first, second, "one already there is not used");
    let mode = fs::metadata(&first).expect("made").permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}
