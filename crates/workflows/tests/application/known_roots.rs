use std::path::Path;
use std::sync::Arc;

use shared::KnownRoots;
use workflows::{
    CreateWorkflowProfileCommand, ListArtifactsQuery, ReadArtifactDocumentQuery,
    UnwatchArtifactsCommand, WatchArtifactsCommand, WorkflowError,
};

use crate::fakes::{ROOT, with_profile};

/// Only folders under `0` are known.
struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

/// The error refuses `ROOT` as unknown.
fn is_unknown(error: Option<WorkflowError>) -> bool {
    matches!(error, Some(WorkflowError::UnknownRoot(root)) if root == ROOT)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_root_that_is_no_open_project_nor_session_folder_is_refused() {
    let fixture = with_profile();
    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));

    let artifacts = fixture.handlers.list_artifacts.handle(ListArtifactsQuery {
        root: ROOT.to_owned(),
        branch: Some("main".to_owned()),
        session_name: None,
        feature: None,
        ticket: None,
    });
    let document = fixture
        .handlers
        .read_artifact_document
        .handle(ReadArtifactDocumentQuery {
            root: ROOT.to_owned(),
            path: "README.md".to_owned(),
        });
    let watch = fixture
        .handlers
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: ROOT.to_owned(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        });
    let profile = fixture
        .handlers
        .create_workflow_profile
        .handle(CreateWorkflowProfileCommand {
            root: ROOT.to_owned(),
        });

    assert!(is_unknown(artifacts.err()));
    assert!(is_unknown(document.err()));
    assert!(is_unknown(watch.err()));
    assert!(is_unknown(profile.err()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_known_root_is_served_and_any_root_can_still_be_unwatched() {
    let fixture = with_profile();
    fixture.handlers.restrict_roots_to(Arc::new(Only(ROOT)));
    fixture
        .handlers
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: ROOT.to_owned(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("a known root is watched");

    fixture
        .handlers
        .restrict_roots_to(Arc::new(Only("/elsewhere")));
    assert!(
        fixture
            .handlers
            .unwatch_artifacts
            .handle(UnwatchArtifactsCommand {
                root: ROOT.to_owned()
            })
            .is_ok()
    );
}
