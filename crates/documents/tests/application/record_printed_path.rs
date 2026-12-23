use std::path::PathBuf;

use documents::{
    DocumentError, DocumentKindView, DocumentOriginView, DocumentView, RecordPrintedPathCommand,
};
use sessions::SessionId;
use test_support::abs;

use crate::fakes::{Fixture, Node, fixture, spelled};

fn click(fixture: &Fixture, path: &str) -> Result<DocumentView, DocumentError> {
    fixture
        .handlers
        .record_printed_path
        .handle(&RecordPrintedPathCommand {
            session_id: fixture.session.to_string(),
            path: path.to_owned(),
        })
}

#[test]
fn any_regular_file_the_user_clicks_is_the_sessions_and_says_what_it_is() {
    let mut fixture = fixture();
    fixture.files.file("/tmp/shot.png");
    fixture
        .files
        .bytes("/work/app/src/main.rs", b"fn main() {}\n");
    fixture.files.bytes("/tmp/data.bin", b"\0\x01\x02");

    let shot = click(&fixture, &abs("/tmp/shot.png")).expect("recorded");
    let code = click(&fixture, "src/main.rs:12:5").expect("recorded");
    let data = click(&fixture, &abs("/tmp/data.bin")).expect("recorded");

    assert_eq!(shot.kind, DocumentKindView::Image);
    assert_eq!(shot.origin, DocumentOriginView::Printed);
    assert_eq!(code.kind, DocumentKindView::Text);
    assert_eq!(code.path, abs("/work/app/src/main.rs"));
    assert_eq!(data.kind, DocumentKindView::System);
    assert_eq!(
        fixture.paths(),
        spelled(&["/tmp/data.bin", "/work/app/src/main.rs", "/tmp/shot.png"])
    );
    assert_eq!(
        fixture.added(),
        [Vec::new(), Vec::new(), Vec::<PathBuf>::new()],
        "what the user clicked is not new to them"
    );
}

#[test]
fn clicking_a_document_the_session_has_leaves_it_as_it_was() {
    let mut fixture = fixture();
    fixture.files.file("/tmp/a.png");
    fixture.files.file("/tmp/b.png");
    fixture.tool("Write", "/tmp/a.png", None);
    fixture.tool("Write", "/tmp/b.png", None);
    fixture.added();

    let clicked = click(&fixture, &abs("/tmp/a.png")).expect("recorded");

    assert_eq!(clicked.origin, DocumentOriginView::Written);
    assert_eq!(fixture.paths(), spelled(&["/tmp/b.png", "/tmp/a.png"]));
    assert!(fixture.added().is_empty());
}

#[test]
fn a_name_that_looks_like_a_line_is_found_as_it_is_written() {
    let fixture = fixture();
    fixture.files.file("/work/app/notes(1).png");
    assert_eq!(
        click(&fixture, "notes(1).png").expect("recorded").name,
        "notes(1).png"
    );
}

#[test]
fn what_is_no_regular_file_of_this_machine_is_refused() {
    let fixture = fixture();
    fixture.files.put("/tmp/pipe", Node::Other);
    fixture.files.file("/proc/self/environ");

    assert!(matches!(
        click(&fixture, "//host/share/a.png"),
        Err(DocumentError::NetworkPath(_))
    ));
    assert!(matches!(
        click(&fixture, "\\\\host\\share\\a.png"),
        Err(DocumentError::NetworkPath(_))
    ));
    assert!(fixture.files.asked.lock().expect("lock").is_empty());
    assert!(matches!(
        click(&fixture, "https://x.dev/a.png"),
        Err(DocumentError::InvalidPath(_))
    ));
    assert!(matches!(
        click(&fixture, &abs("/tmp/pipe")),
        Err(DocumentError::NotAFile(_))
    ));
    assert!(matches!(
        click(&fixture, &abs("/tmp/gone.png")),
        Err(DocumentError::NotFound(_))
    ));
    #[cfg(unix)]
    assert!(matches!(
        click(&fixture, "/proc/self/environ"),
        Err(DocumentError::NotAFile(_))
    ));
    assert!(fixture.paths().is_empty());
}

#[test]
fn a_session_that_is_not_open_is_not_found() {
    let mut fixture = fixture();
    fixture.session = SessionId::new();
    assert_eq!(
        click(&fixture, "a.png"),
        Err(DocumentError::SessionNotFound(fixture.session.to_string()))
    );
}
