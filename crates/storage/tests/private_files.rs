//! What the app keeps is the user's alone: its folder 0700, its files 0600, whether this start
//! creates them or an older build left them open to others (the database's own: `startup.rs`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::Path;
use test_support::unix::{PermissionsExt, symlink};

use storage::{create_own_private_dir, create_private_dir, make_app_data_private};
use test_support::scratch_dir;

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

/// A file open to everyone, as the older builds left them.
fn open_file(path: &Path) {
    fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    fs::write(path, "x").expect("file");
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).expect("mode");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn what_an_older_build_left_open_to_others_is_closed() {
    let scratch = scratch_dir();
    let app = scratch.path().join("tack-ide");
    let files = [
        "state.db",
        "state.db-wal",
        "state.db.bak-3",
        "login-environment.json",
        "logs/tack-ide.2026-12-01.log",
        "preview/snapshots/1-0.png",
    ];
    for file in files {
        open_file(&app.join(file));
    }
    let folders = ["", "logs", "preview", "preview/snapshots"];
    for folder in folders {
        fs::set_permissions(app.join(folder), fs::Permissions::from_mode(0o755)).expect("mode");
    }

    make_app_data_private(&app).expect("private");

    for folder in folders {
        assert_eq!(mode(&app.join(folder)), 0o700, "{folder}");
    }
    for file in files {
        assert_eq!(mode(&app.join(file)), 0o600, "{file}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_first_start_gets_its_folders_private() {
    let scratch = scratch_dir();
    let app = scratch.path().join("share").join("tack-ide");

    make_app_data_private(&app).expect("private");

    for folder in ["", "logs", "preview", "preview/snapshots"] {
        assert_eq!(mode(&app.join(folder)), 0o700, "{folder}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_file_elsewhere_that_a_link_names_keeps_its_mode() {
    let scratch = scratch_dir();
    let app = scratch.path().join("tack-ide");
    let elsewhere = scratch.path().join("elsewhere.txt");
    open_file(&elsewhere);
    fs::create_dir_all(&app).expect("folder");
    symlink(&elsewhere, app.join("link")).expect("link");

    make_app_data_private(&app).expect("private");

    assert_eq!(mode(&elsewhere), 0o644);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn creating_a_folder_that_exists_leaves_it_as_it_is() {
    let scratch = scratch_dir();
    let shared = scratch.path().join("shared");
    fs::create_dir(&shared).expect("folder");
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o755)).expect("mode");

    create_private_dir(&shared.join("mine")).expect("created");

    assert_eq!(mode(&shared), 0o755);
    assert_eq!(mode(&shared.join("mine")), 0o700);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_folder_of_its_own_is_never_one_that_was_there() {
    let scratch = scratch_dir();

    let first = create_own_private_dir(scratch.path(), "tack-ide-preview").expect("first");
    let second = create_own_private_dir(scratch.path(), "tack-ide-preview").expect("second");

    assert_ne!(
        first, second,
        "one already there (another user's) is not used"
    );
    assert_eq!((mode(&first), mode(&second)), (0o700, 0o700));
}
