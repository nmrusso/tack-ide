use workflows::{ReadArtifactDocumentQuery, WorkflowError};

use crate::fakes::{ROOT, fixture};

fn query(path: &str) -> ReadArtifactDocumentQuery {
    ReadArtifactDocumentQuery {
        root: ROOT.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn returns_the_document_text() {
    let fixture = fixture();
    fixture
        .files
        .write(ROOT, ".CHANGELOG/A-1/feature.md", "# Feature\n");
    let document = fixture
        .handlers
        .read_artifact_document
        .handle(query("./.CHANGELOG/A-1/feature.md"))
        .expect("read");
    assert_eq!(document.path, ".CHANGELOG/A-1/feature.md");
    assert_eq!(document.content, "# Feature\n");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_missing_document_is_not_found() {
    let fixture = fixture();
    assert!(matches!(
        fixture
            .handlers
            .read_artifact_document
            .handle(query("nope.md")),
        Err(WorkflowError::NotFound(path)) if path == "nope.md"
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_path_leaving_the_root_is_rejected() {
    let fixture = fixture();
    for path in ["../secrets.md", "/etc/passwd"] {
        assert!(matches!(
            fixture.handlers.read_artifact_document.handle(query(path)),
            Err(WorkflowError::PathOutsideRoot(_))
        ));
    }
}
