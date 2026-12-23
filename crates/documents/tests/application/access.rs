//! What a session may read, open and show: only what it has, still the file it was.

use documents::{
    DocumentError, OpenDocumentCommand, ReadDocumentQuery, RecordPrintedPathCommand,
    RevealDocumentCommand,
};
use files::FileContentView;
use sessions::SessionId;
use test_support::abs;

use crate::fakes::{Fixture, Node, fixture};

fn read(fixture: &Fixture, path: &str) -> Result<FileContentView, DocumentError> {
    fixture.handlers.read_document.handle(&ReadDocumentQuery {
        session_id: fixture.session.to_string(),
        path: abs(path),
    })
}

fn open(fixture: &Fixture, path: &str) -> Result<(), DocumentError> {
    fixture.handlers.open_document.handle(&OpenDocumentCommand {
        session_id: fixture.session.to_string(),
        path: abs(path),
    })
}

fn reveal(fixture: &Fixture, path: &str) -> Result<(), DocumentError> {
    fixture
        .handlers
        .reveal_document
        .handle(&RevealDocumentCommand {
            session_id: fixture.session.to_string(),
            path: abs(path),
        })
}

/// All three refuse `path`, the desktop not asked, with the error `expected` accepts.
fn assert_refused(fixture: &Fixture, path: &str, expected: fn(&DocumentError) -> bool) {
    for refusal in [
        read(fixture, path).expect_err("not read"),
        open(fixture, path).expect_err("not opened"),
        reveal(fixture, path).expect_err("not shown"),
    ] {
        assert!(expected(&refusal), "{path}: {refusal:?}");
    }
    assert!(fixture.desktop.asked.lock().expect("lock").is_empty());
}

#[test]
fn a_document_of_the_session_is_read_opened_and_shown_wherever_it_is() {
    let fixture = fixture();
    fixture.files.file("/elsewhere/shot.png");
    fixture.tool("Write", "/elsewhere/shot.png", None);
    let path = abs("/elsewhere/shot.png");

    assert_eq!(
        read(&fixture, "/elsewhere/shot.png"),
        Ok(FileContentView::Image { data: path.clone() })
    );
    open(&fixture, "/elsewhere/shot.png").expect("opened");
    reveal(&fixture, "/elsewhere/shot.png").expect("shown");
    assert_eq!(
        *fixture.desktop.asked.lock().expect("lock"),
        [format!("open {path}"), format!("reveal {path}")]
    );
}

#[test]
fn a_path_the_session_does_not_have_is_refused() {
    let mut fixture = fixture();
    fixture.files.file("/tmp/shot.png");
    fixture.files.file("/tmp/secret.txt");
    fixture.tool("Write", "/tmp/shot.png", None);

    let not_recorded = |error: &DocumentError| matches!(error, DocumentError::NotRecorded(_));
    assert_refused(&fixture, "/tmp/secret.txt", not_recorded);
    assert_refused(&fixture, "/tmp/../tmp/shot.png", |error| {
        // The very path only (Windows drops the `..` before it gets here).
        cfg!(windows) || matches!(error, DocumentError::NotRecorded(_))
    });
    fixture.session = SessionId::new();
    assert_refused(&fixture, "/tmp/shot.png", not_recorded);
}

#[test]
fn a_document_whose_file_is_gone_says_so_and_is_refused() {
    let fixture = fixture();
    fixture.files.file("/tmp/shot.png");
    fixture.tool("Write", "/tmp/shot.png", None);
    fixture.files.remove("/tmp/shot.png");

    assert!(fixture.list()[0].missing);
    assert_refused(&fixture, "/tmp/shot.png", |error| {
        matches!(error, DocumentError::NotFound(_))
    });
}

#[test]
fn a_link_or_a_device_in_the_place_of_a_document_is_refused() {
    let fixture = fixture();
    fixture.files.file("/home/ana/secret.txt");
    for node in [Node::Link("/home/ana/secret.txt"), Node::Other] {
        fixture.files.file("/tmp/notes.txt");
        fixture.tool("Write", "/tmp/notes.txt", None);
        fixture.files.put("/tmp/notes.txt", node);

        assert!(fixture.list()[0].missing);
        assert_refused(&fixture, "/tmp/notes.txt", |error| {
            matches!(error, DocumentError::NotAFile(_))
        });
    }
}

#[test]
fn only_a_document_that_is_no_program_is_opened_even_when_the_user_clicked_it() {
    let fixture = fixture();
    let script = b"#!/bin/sh\n".as_slice();
    for (path, bytes) in [
        ("/tmp/run.sh", b"echo".as_slice()),
        ("/tmp/app.desktop", b"x"),
        ("/tmp/Setup.exe", b"x"),
        ("/tmp/Tack.AppImage", b"x"),
        ("/tmp/letter.docm", b"PK"),
        ("/tmp/rows.xlsm", b"PK"),
        ("/tmp/rows.slk", b"ID;P"),
        ("/tmp/query.iqy", b"WEB"),
        ("/tmp/update.msu", b"x"),
        ("/tmp/look.theme", b"x"),
        ("/tmp/page.website", b"x"),
        ("/tmp/shot.png.wsb", b"x"),
        ("/tmp/main.rs", b"fn main() {}"),
        ("/tmp/LICENSE", b"text"),
        ("/tmp/notes.txt", script),
        ("/tmp/launcher.md", b"[Desktop Entry]\nExec=x"),
    ] {
        fixture.files.bytes(path, bytes);
        fixture
            .handlers
            .record_printed_path
            .handle(&RecordPrintedPathCommand {
                session_id: fixture.session.to_string(),
                path: abs(path),
            })
            .expect("recorded");

        assert_eq!(
            open(&fixture, path),
            Err(DocumentError::Executable(abs(path)))
        );
        assert!(fixture.desktop.asked.lock().expect("lock").is_empty());
        read(&fixture, path).expect("it is still read");
        reveal(&fixture, path).expect("and shown in its folder");
        fixture.desktop.asked.lock().expect("lock").clear();
    }
}
