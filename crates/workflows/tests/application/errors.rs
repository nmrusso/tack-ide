//! A port that fails keeps its cause: the error a handler returns has the port's error in its
//! `source()` chain, so the cause reaches the logged command failure.

use std::error::Error;
use std::io;

use shared::FailureCause;
use workflows::{ReadArtifactDocumentQuery, ResolveSessionWorkflowQuery, WorkflowError};

use crate::fakes::{ROOT, fixture, with_profile};

/// The I/O error of `kind` somewhere in `error`'s cause chain (held in a `FailureCause`).
fn io_cause(error: &WorkflowError, kind: io::ErrorKind) -> Option<&io::Error> {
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

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_profile_that_cannot_be_read_keeps_its_io_error() {
    let fixture = fixture();
    fixture.source.fail_with(io::ErrorKind::PermissionDenied);

    let error = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: ROOT.to_owned(),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect_err("the profile cannot be read");

    assert!(matches!(error, WorkflowError::Io { .. }), "{error:?}");
    assert!(
        io_cause(&error, io::ErrorKind::PermissionDenied).is_some(),
        "{error:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_document_that_cannot_be_read_keeps_its_io_error() {
    let fixture = with_profile();
    fixture.files.fail_with(io::ErrorKind::PermissionDenied);

    let error = fixture
        .handlers
        .read_artifact_document
        .handle(ReadArtifactDocumentQuery {
            root: ROOT.to_owned(),
            path: "docs/notes.md".to_owned(),
        })
        .expect_err("the document cannot be read");

    assert!(matches!(error, WorkflowError::Io { .. }), "{error:?}");
    assert!(
        io_cause(&error, io::ErrorKind::PermissionDenied).is_some(),
        "{error:?}"
    );
}
