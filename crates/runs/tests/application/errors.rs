//! A port that fails keeps its cause: the error a handler returns has the port's error in its
//! `source()` chain, so the cause reaches the logged command failure.

use std::error::Error;
use std::io;

use runs::{
    CapturePreviewCommand, OpenPreviewCommand, PreviewAnnotationView, PreviewRectView, PreviewView,
    RunError, SendPreviewAnnotationsCommand, SnapshotAreaView, StopRunCommand,
};
use shared::FailureCause;

use crate::fakes::{Fixture, WORKTREE, fixture};

/// The I/O error of `kind` somewhere in `error`'s cause chain (held in a `FailureCause`).
fn io_cause(error: &RunError, kind: io::ErrorKind) -> Option<&io::Error> {
    let mut next: Option<&(dyn Error + 'static)> = Some(error);
    while let Some(current) = next {
        let held = current
            .downcast_ref::<FailureCause>()
            .and_then(FailureCause::downcast_ref::<io::Error>);
        if let Some(io) = held.filter(|io| io.kind() == kind) {
            return Some(io);
        }
        next = current.source();
    }
    None
}

fn open(fixture: &Fixture) -> PreviewView {
    fixture
        .handlers
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: Some(WORKTREE.to_owned()),
            run_id: None,
            url: Some("http://localhost:5173/".to_owned()),
            bounds: PreviewRectView {
                x: 0.0,
                y: 0.0,
                width: 800.0,
                height: 600.0,
            },
            visible: true,
        })
        .expect("opened")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_snapshot_that_cannot_be_written_keeps_its_io_error() {
    let fixture = fixture();
    let preview = open(&fixture);
    fixture.preview_files.fail_with(io::ErrorKind::StorageFull);

    let error = fixture
        .handlers
        .capture_preview
        .handle(CapturePreviewCommand {
            preview_id: preview.id,
            area: SnapshotAreaView::Visible,
        })
        .expect_err("the disk is full");

    assert!(matches!(error, RunError::Files(_)), "{error:?}");
    assert!(
        io_cause(&error, io::ErrorKind::StorageFull).is_some(),
        "{error:?}"
    );
}

#[test]
fn a_message_the_session_cannot_take_keeps_why() {
    let fixture = fixture();
    fixture.prompt.fail_with(io::ErrorKind::BrokenPipe);

    let error = fixture
        .handlers
        .send_preview_annotations
        .handle(SendPreviewAnnotationsCommand {
            session_id: fixture.session.to_string(),
            subagent_id: None,
            worktree: None,
            annotations: vec![PreviewAnnotationView {
                image_path: None,
                url: None,
                selector: None,
                width: None,
                height: None,
                source: None,
                note: Some("look at this".to_owned()),
            }],
            note: None,
        })
        .expect_err("the session's terminal is gone");

    assert!(matches!(error, RunError::SendFailed(_)), "{error:?}");
    assert!(
        io_cause(&error, io::ErrorKind::BrokenPipe).is_some(),
        "{error:?}"
    );
}

#[test]
fn an_unknown_run_is_named_by_its_typed_id() {
    let fixture = fixture();
    let run_id = runs::RunId::new();

    let error = fixture
        .handlers
        .stop_run
        .handle(StopRunCommand {
            run_id: run_id.to_string(),
        })
        .expect_err("no such run");

    assert!(
        matches!(error, RunError::RunNotFound(id) if id == run_id),
        "{error:?}"
    );
}
