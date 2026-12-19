//! Upgrading from the old name: on the first start, the old build's data folder and its webview
//! folders move to the new names, unless the old build is still running, the new ones exist
//! already, or the move fails (rename-tack-ide S4, S5, S6, S7, S9).
//!
//! Every test runs against base dirs in a scratch folder: the user's real data, local data and
//! cache dirs are never touched.
//!
//! A test binary of its own (not in `app/`): some tests hold an instance lock, and a child forked
//! by another test while it is held would inherit it (see `instance_lock.rs`).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tack_ide_lib::instance_lock::{InstanceLock, lock_path_in};
use tack_ide_lib::legacy_data::{
    BaseDirs, FolderOutcome, IDENTIFIER, LegacyDataError, LegacyDataMigration, LegacyFolder,
};
use test_support::{ScratchDir, scratch_dir};

const OLD_APP: &str = "ai-sessions-ide";
const NEW_APP: &str = "tack-ide";
const OLD_ID: &str = "dev.aisessionsides.desktop";

/// The user's base dirs, inside `scratch`. Local data and data are one folder, as on Linux.
fn base_dirs(scratch: &ScratchDir) -> BaseDirs {
    BaseDirs {
        data: scratch.folder("share"),
        local_data: scratch.folder("share"),
        cache: scratch.folder("cache"),
    }
}

/// Every file under `dir`, relative to it, with its contents (sorted).
fn files_in(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).expect("listable") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(dir).expect("inside").to_path_buf();
                files.push((relative, fs::read_to_string(&path).expect("readable")));
            }
        }
    }
    files.sort();
    files
}

/// An old build's data folder: database, lock, logs, previews, cached environment.
fn old_data_folder(scratch: &ScratchDir) -> PathBuf {
    scratch.write("share/ai-sessions-ide/state.db", "sessions and sets");
    scratch.write("share/ai-sessions-ide/instance.lock", "4242\n");
    scratch.write(
        "share/ai-sessions-ide/logs/ai-sessions-ide.2026-12-14.log",
        "old lines",
    );
    scratch.write("share/ai-sessions-ide/preview/profile/cookies", "a preview");
    scratch.write("share/ai-sessions-ide/login-environment.json", "{}");
    scratch.path().join("share").join(OLD_APP)
}

/// An old build's webview folders (local storage in the data one).
fn old_webview_folders(scratch: &ScratchDir) -> (PathBuf, PathBuf) {
    scratch.write(
        "share/dev.aisessionsides.desktop/localstorage/app.localstorage",
        "ai-sessions-ide.panels",
    );
    scratch.write("cache/dev.aisessionsides.desktop/WebKitCache/v", "cached");
    (
        scratch.path().join("share").join(OLD_ID),
        scratch.path().join("cache").join(OLD_ID),
    )
}

fn failing_rename(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::PermissionDenied))
}

fn cross_device_rename(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::CrossesDevices))
}

#[test]
fn the_new_identifier_is_the_bundle_identifier() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(path).expect("config")).expect("json");

    assert_eq!(config["identifier"], IDENTIFIER);
}

#[test]
fn without_old_folders_nothing_happens_and_nothing_is_created() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);

    let report = LegacyDataMigration::new(base).run();

    assert!(report.outcomes().is_empty(), "{report:?}");
    assert!(report.error().is_none());
    assert!(files_in(scratch.path()).is_empty());
    assert!(!scratch.path().join("share").join(NEW_APP).exists());
}

// S4
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_old_data_folder_alone_is_moved_whole_to_the_new_name() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let old = old_data_folder(&scratch);
    let before = files_in(&old);
    let new = scratch.path().join("share").join(NEW_APP);

    let report = LegacyDataMigration::new(base).run();

    assert!(report.error().is_none(), "{report:?}");
    assert_eq!(
        report.outcomes(),
        [FolderOutcome::Moved {
            folder: LegacyFolder::AppData,
            from: old.clone(),
            to: new.clone(),
        }]
    );
    assert!(!old.exists(), "moved, not copied");
    assert_eq!(
        files_in(&new),
        before,
        "database, lock, logs, previews, all of it"
    );
}

// S4
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_old_lock_is_released_once_moved_so_the_app_can_take_its_own() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    old_data_folder(&scratch);

    let report = LegacyDataMigration::new(base).run();
    assert!(report.error().is_none(), "{report:?}");

    let lock = InstanceLock::acquire(&lock_path_in(&scratch.path().join("share")))
        .expect("the moved lock file is free");
    drop(lock);
}

// S5
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Windows file semantics (sharing, locks, special files)"
)]
fn while_the_old_app_holds_its_lock_nothing_moves_and_the_user_is_told_to_close_it() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let old = old_data_folder(&scratch);
    let (old_webview, old_cache) = old_webview_folders(&scratch);
    let held = old.join("instance.lock");
    let old_app = InstanceLock::acquire(&held).expect("the old app runs");
    let before = files_in(scratch.path());

    let report = LegacyDataMigration::new(base).run();

    assert!(
        matches!(report.error(), Some(LegacyDataError::OldAppRunning(path)) if path == &held),
        "{report:?}"
    );
    assert!(report.outcomes().is_empty(), "{report:?}");
    let message = report.error().expect("an error").to_string();
    assert!(message.contains("AI Sessions IDE"), "{message}");
    assert!(message.contains("close it"), "{message}");
    drop(old_app);
    assert_eq!(files_in(scratch.path()), before, "nothing moved");
    assert!(old_webview.exists() && old_cache.exists());
    assert!(!scratch.path().join("share").join(NEW_APP).exists());
    assert!(!scratch.path().join("share").join(IDENTIFIER).exists());
}

// S6
#[test]
fn with_both_folders_nothing_moves_or_merges_and_the_new_one_is_used() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let old = old_data_folder(&scratch);
    scratch.write("share/tack-ide/state.db", "the new app's");
    let new = scratch.path().join("share").join(NEW_APP);
    let before = files_in(scratch.path());

    let report = LegacyDataMigration::new(base).run();

    assert!(report.error().is_none(), "{report:?}");
    assert_eq!(
        report.outcomes(),
        [FolderOutcome::BothKept {
            folder: LegacyFolder::AppData,
            old,
            new,
        }]
    );
    assert_eq!(files_in(scratch.path()), before, "both left as they were");
}

// S7
#[test]
fn a_failed_move_leaves_the_old_folder_intact_and_reports_it() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let old = old_data_folder(&scratch);
    let before = files_in(scratch.path());

    let report = LegacyDataMigration::new(base)
        .renaming_with(failing_rename)
        .run();

    assert!(
        matches!(
            report.error(),
            Some(LegacyDataError::Move { from, source, .. })
                if from == &old && source.kind() == io::ErrorKind::PermissionDenied
        ),
        "{report:?}"
    );
    let message = report.error().expect("an error").to_string();
    assert!(message.contains("left as it was"), "{message}");
    assert_eq!(
        files_in(scratch.path()),
        before,
        "old intact, no partial copy"
    );
    assert!(!scratch.path().join("share").join(NEW_APP).exists());
}

// S7
#[test]
fn a_move_across_file_systems_is_not_copied_but_left_for_the_user() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let old = old_data_folder(&scratch);
    let before = files_in(scratch.path());

    let report = LegacyDataMigration::new(base)
        .renaming_with(cross_device_rename)
        .run();

    assert!(
        matches!(report.error(), Some(LegacyDataError::CrossDevice { from, .. }) if from == &old),
        "{report:?}"
    );
    let message = report.error().expect("an error").to_string();
    assert!(message.contains("different file systems"), "{message}");
    assert_eq!(files_in(scratch.path()), before, "nothing copied");
}

// S7
#[test]
fn a_failed_move_stops_the_ones_after_it() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    old_data_folder(&scratch);
    old_webview_folders(&scratch);
    let before = files_in(scratch.path());

    let report = LegacyDataMigration::new(base)
        .renaming_with(failing_rename)
        .run();

    assert!(report.error().is_some());
    assert!(report.outcomes().is_empty(), "{report:?}");
    assert_eq!(files_in(scratch.path()), before);
}

// S9
#[test]
fn old_identifier_webview_folders_move_when_the_new_identifier_has_none() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let (old_webview, old_cache) = old_webview_folders(&scratch);
    let new_webview = scratch.path().join("share").join(IDENTIFIER);
    let new_cache = scratch.path().join("cache").join(IDENTIFIER);
    let storage = files_in(&old_webview);

    let report = LegacyDataMigration::new(base).run();

    assert!(report.error().is_none(), "{report:?}");
    assert_eq!(
        report.outcomes(),
        [
            FolderOutcome::Moved {
                folder: LegacyFolder::WebviewData,
                from: old_webview.clone(),
                to: new_webview.clone(),
            },
            FolderOutcome::Moved {
                folder: LegacyFolder::WebviewCache,
                from: old_cache.clone(),
                to: new_cache.clone(),
            },
        ]
    );
    assert!(!old_webview.exists() && !old_cache.exists());
    assert_eq!(files_in(&new_webview), storage, "local storage survives");
    assert!(new_cache.join("WebKitCache").join("v").exists());
}

// S9
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_data_folder_and_the_webview_folders_move_together() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    old_data_folder(&scratch);
    old_webview_folders(&scratch);

    let report = LegacyDataMigration::new(base).run();

    assert!(report.error().is_none(), "{report:?}");
    let moved: Vec<LegacyFolder> = report
        .outcomes()
        .iter()
        .map(|outcome| match outcome {
            FolderOutcome::Moved { folder, .. } | FolderOutcome::BothKept { folder, .. } => *folder,
        })
        .collect();
    assert_eq!(
        moved,
        [
            LegacyFolder::AppData,
            LegacyFolder::WebviewData,
            LegacyFolder::WebviewCache
        ]
    );
    assert!(
        scratch
            .path()
            .join("share")
            .join(NEW_APP)
            .join("state.db")
            .exists()
    );
}

// S9 + S6
#[test]
fn an_old_webview_folder_is_left_alone_when_the_new_identifier_has_one() {
    let scratch = scratch_dir();
    let base = base_dirs(&scratch);
    let (old_webview, old_cache) = old_webview_folders(&scratch);
    scratch.write(
        "share/io.github.nmrusso.tack-ide/localstorage/app.localstorage",
        "new",
    );
    let new_webview = scratch.path().join("share").join(IDENTIFIER);

    let report = LegacyDataMigration::new(base).run();

    assert!(report.error().is_none(), "{report:?}");
    assert_eq!(
        report.outcomes(),
        [
            FolderOutcome::BothKept {
                folder: LegacyFolder::WebviewData,
                old: old_webview.clone(),
                new: new_webview.clone(),
            },
            FolderOutcome::Moved {
                folder: LegacyFolder::WebviewCache,
                from: old_cache,
                to: scratch.path().join("cache").join(IDENTIFIER),
            },
        ]
    );
    assert!(old_webview.exists());
    assert_eq!(
        fs::read_to_string(new_webview.join("localstorage/app.localstorage")).expect("kept"),
        "new"
    );
}
