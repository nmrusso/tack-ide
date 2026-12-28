//! Resting the mouse on a printed path: the picture a click would open, and nothing else.

use documents::{
    DocumentError, PreviewPrintedImageQuery, ReadDocumentQuery, RecordPrintedPathCommand,
};
use files::FileContentView;
use sessions::SessionId;
use test_support::{abs, abs_path};

use crate::fakes::{Fixture, Node, fixture};

fn hover(fixture: &Fixture, path: &str) -> Result<Option<String>, DocumentError> {
    fixture
        .handlers
        .preview_printed_image
        .handle(&PreviewPrintedImageQuery {
            session_id: fixture.session.to_string(),
            path: path.to_owned(),
        })
}

/// The path of the file a click on `path` opens.
fn clicked(fixture: &Fixture, path: &str) -> String {
    fixture
        .handlers
        .record_printed_path
        .handle(&RecordPrintedPathCommand {
            session_id: fixture.session.to_string(),
            path: path.to_owned(),
        })
        .expect("recorded")
        .path
}

#[test]
fn the_picture_shown_is_the_file_a_click_opens() {
    let fixture = fixture();
    fixture.sessions.change(fixture.session, |session| {
        session.folders.insert(0, abs_path("/work/tree"));
    });
    for path in [
        "/work/app/shots/a.png",
        "/work/app/b.png",
        "/work/tree/b.png",
        "/home/ana/c.webp",
        "/tmp/d.JPG",
    ] {
        fixture.files.file(path);
    }
    fixture.files.put("/tmp/last", Node::Link("/tmp/d.JPG"));

    for (printed, file) in [
        ("shots/a.png".to_owned(), "/work/app/shots/a.png"),
        ("./shots/a.png:12:3".to_owned(), "/work/app/shots/a.png"),
        ("(shots/a.png).".to_owned(), "/work/app/shots/a.png"),
        ("b.png".to_owned(), "/work/tree/b.png"),
        ("~/c.webp".to_owned(), "/home/ana/c.webp"),
        (abs("/tmp/d.JPG"), "/tmp/d.JPG"),
        (abs("/tmp/last"), "/tmp/d.JPG"),
    ] {
        // The fake reader's picture says which file it is.
        assert_eq!(hover(&fixture, &printed), Ok(Some(abs(file))), "{printed}");
        assert_eq!(clicked(&fixture, &printed), abs(file), "{printed}");
    }
}

#[test]
fn a_file_that_is_no_image_by_the_name_it_resolves_to_is_not_opened() {
    let fixture = fixture();
    fixture.files.bytes("/tmp/secret.txt", b"secret");
    fixture.files.bytes("/tmp/LICENSE", b"text");
    fixture.files.file("/tmp/report.pdf");
    fixture
        .files
        .put("/tmp/shot.png", Node::Link("/tmp/secret.txt"));
    // As it is written it is this file, though without its line it would be a picture.
    fixture.files.bytes("/work/app/a.png:1", b"text");
    fixture.files.file("/work/app/a.png");

    for printed in [
        abs("/tmp/secret.txt"),
        abs("/tmp/LICENSE"),
        abs("/tmp/report.pdf"),
        abs("/tmp/shot.png"),
        "a.png:1".to_owned(),
    ] {
        assert_eq!(hover(&fixture, &printed), Ok(None), "{printed}");
    }
    assert!(fixture.files.heads.lock().expect("lock").is_empty());
    assert!(fixture.reader.asked.lock().expect("lock").is_empty());
}

#[test]
fn a_file_that_holds_no_picture_to_show_gives_nothing() {
    let fixture = fixture();
    let shot = abs("/tmp/shot.png");
    fixture.files.file("/tmp/shot.png");
    for answer in [
        Ok(FileContentView::Binary { size: 3 }),
        Ok(FileContentView::TooLarge { size: 9, limit: 8 }),
        // Gone, or something else in its place, since it was found.
        Err(DocumentError::NotFound(shot.clone())),
        Err(DocumentError::NotAFile(shot.clone())),
    ] {
        fixture.reader.answer("/tmp/shot.png", answer.clone());
        assert_eq!(hover(&fixture, &shot), Ok(None), "{answer:?}");
    }
}

#[test]
fn a_path_with_no_file_of_this_machine_shows_nothing() {
    let fixture = fixture();
    fixture.files.put("/tmp/pipe.png", Node::Other);
    fixture.files.file("/proc/self/shot.png");

    for printed in [
        "//host/share/a.png",
        "\\\\host\\share\\a.png",
        "file://host/a.png",
        "https://x.dev/a.png",
        "",
    ] {
        assert_eq!(hover(&fixture, printed), Ok(None), "{printed}");
    }
    assert!(
        fixture.files.asked.lock().expect("lock").is_empty(),
        "the disk was asked"
    );

    assert_eq!(hover(&fixture, &abs("/tmp/pipe.png")), Ok(None));
    assert_eq!(hover(&fixture, &abs("/tmp/gone.png")), Ok(None));
    #[cfg(unix)]
    assert_eq!(hover(&fixture, "/proc/self/shot.png"), Ok(None));
    assert!(fixture.reader.asked.lock().expect("lock").is_empty());
}

#[test]
fn a_preview_leaves_no_document_and_gives_no_access() {
    let mut fixture = fixture();
    fixture.files.file("/tmp/shot.png");
    let shot = abs("/tmp/shot.png");

    assert!(hover(&fixture, &shot).expect("asked").is_some());

    assert!(fixture.paths().is_empty());
    assert!(fixture.added().is_empty(), "nothing is published");
    assert_eq!(
        fixture.handlers.read_document.handle(&ReadDocumentQuery {
            session_id: fixture.session.to_string(),
            path: shot.clone(),
        }),
        Err(DocumentError::NotRecorded(shot))
    );
}

#[test]
fn a_bad_id_a_session_that_is_not_open_and_an_unreadable_file_are_errors() {
    let mut fixture = fixture();
    let shot = abs("/tmp/shot.png");
    fixture.files.file("/tmp/shot.png");
    let unreadable = DocumentError::Unreadable {
        path: shot.clone(),
        reason: "permission denied".to_owned(),
    };
    fixture
        .reader
        .answer("/tmp/shot.png", Err(unreadable.clone()));
    assert_eq!(hover(&fixture, &shot), Err(unreadable));

    assert_eq!(
        fixture
            .handlers
            .preview_printed_image
            .handle(&PreviewPrintedImageQuery {
                session_id: "nope".to_owned(),
                path: shot.clone(),
            }),
        Err(DocumentError::InvalidId("nope".to_owned()))
    );
    fixture.session = SessionId::new();
    assert_eq!(
        hover(&fixture, &shot),
        Err(DocumentError::SessionNotFound(fixture.session.to_string()))
    );
}
