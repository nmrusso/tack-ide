use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use test_support::unix::PermissionsExt;

use runs::{
    CapturePreviewCommand, OpenPreviewCommand, PreviewRectView, RunError, SnapshotAreaView,
};
use shared::FailureCause;
use terminals::KillAllTerminalsCommand;

use test_support::{close_database, open_migrated_database, scratch_dir};

use crate::real_modules::build;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Writes `name` in `folder`, last modified `age` ago.
fn written(folder: &Path, name: &str, age: Duration) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, b"\x89PNG\r\n\x1a\n").expect("written");
    fs::File::options()
        .write(true)
        .open(&path)
        .expect("opened")
        .set_modified(SystemTime::now() - age)
        .expect("aged");
    path
}

#[test]
fn snapshots_older_than_a_week_are_deleted_at_startup_and_newer_ones_kept() {
    let data = scratch_dir();
    let snapshots = data.path().join("preview/snapshots");
    fs::create_dir_all(&snapshots).expect("snapshots folder");
    let old = written(&snapshots, "1000-0.png", 8 * DAY);
    let recent = written(&snapshots, "2000-0.png", 6 * DAY);
    let not_a_snapshot = written(&snapshots, "notes.txt", 30 * DAY);
    let database = open_migrated_database(data.path());

    let (terminals, _runs, _host) = build(&database, data.path());

    assert!(!old.exists(), "older than 7 days: deleted");
    assert!(recent.exists(), "newer: kept");
    assert!(not_a_snapshot.exists(), "only snapshots are pruned");
    terminals.kill_all_terminals.handle(KillAllTerminalsCommand);
    close_database(database);
}

/// Its folder is private in the app; the file does not rely on it.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_snapshot_is_readable_by_the_user_only_wherever_its_folder_is() {
    let data = scratch_dir();
    let snapshots = data.path().join("preview/snapshots");
    fs::create_dir_all(&snapshots).expect("snapshots folder");
    fs::set_permissions(&snapshots, fs::Permissions::from_mode(0o755)).expect("an open folder");
    let database = open_migrated_database(data.path());
    let (terminals, runs, _host) = build(&database, data.path());
    let opened = runs
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: None,
            run_id: None,
            url: Some("http://localhost:5173/".to_owned()),
            bounds: PreviewRectView {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            visible: true,
        })
        .expect("opened");

    runs.capture_preview
        .handle(CapturePreviewCommand {
            preview_id: opened.id,
            area: SnapshotAreaView::Visible,
        })
        .expect("captured");

    let modes: Vec<u32> = fs::read_dir(&snapshots)
        .expect("listed")
        .map(|entry| entry.expect("entry").metadata().expect("metadata"))
        .map(|metadata| metadata.permissions().mode() & 0o777)
        .collect();
    assert_eq!(modes, [0o600]);
    terminals.kill_all_terminals.handle(KillAllTerminalsCommand);
    close_database(database);
}

#[test]
fn a_snapshot_that_cannot_be_written_keeps_the_io_error() {
    let data = scratch_dir();
    let preview = data.path().join("preview");
    fs::create_dir_all(&preview).expect("preview folder");
    // A file where the snapshots folder goes: the folder cannot be created.
    fs::write(preview.join("snapshots"), b"").expect("blocking file");
    let database = open_migrated_database(data.path());
    let (terminals, runs, _host) = build(&database, data.path());
    let opened = runs
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: None,
            run_id: None,
            url: Some("http://localhost:5173/".to_owned()),
            bounds: PreviewRectView {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            visible: true,
        })
        .expect("opened");

    let error = runs
        .capture_preview
        .handle(CapturePreviewCommand {
            preview_id: opened.id,
            area: SnapshotAreaView::Visible,
        })
        .expect_err("the snapshots folder cannot be created");

    assert!(matches!(error, RunError::Files(_)), "{error:?}");
    let cause = error.source().expect("a cause");
    let held = cause
        .downcast_ref::<FailureCause>()
        .expect("a failure cause");
    assert!(held.downcast_ref::<io::Error>().is_some(), "{cause:?}");
    terminals.kill_all_terminals.handle(KillAllTerminalsCommand);
    close_database(database);
}
