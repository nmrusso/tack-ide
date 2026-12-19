use std::time::Duration;

use language::{CloseLanguageDocumentCommand, LanguageError, LanguageServerId};
use serde_json::json;

use crate::fakes::{GRACE, LIB_RS, MAIN_RS, ROOT, fixture, stop_calls};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_one_of_several_documents_keeps_the_server() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.open(ROOT, "rust", LIB_RS);

    fixture.close(id, MAIN_RS);
    fixture.clock.advance(GRACE * 10);

    assert_eq!(fixture.stop_unused(), 0);
    let view = fixture.open(ROOT, "rust", LIB_RS);
    assert_eq!(view["server"]["documents"], json!([LIB_RS]));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_the_last_document_stops_the_server_after_the_grace() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    fixture.close(id, MAIN_RS);
    fixture
        .clock
        .advance(GRACE.checked_sub(Duration::from_secs(1)).unwrap());
    assert_eq!(fixture.stop_unused(), 0, "still within the grace");
    assert!(fixture.launcher.calls().is_empty());
    fixture.clock.advance(Duration::from_secs(1));

    assert_eq!(fixture.stop_unused(), 1);
    assert_eq!(fixture.launcher.calls(), stop_calls(id));
    assert!(fixture.live().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reopening_within_the_grace_cancels_the_stop() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.close(id, MAIN_RS);
    fixture
        .clock
        .advance(GRACE.checked_sub(Duration::from_secs(1)).unwrap());

    let again = fixture.open(ROOT, "rust", MAIN_RS);
    fixture.clock.advance(GRACE * 10);

    assert_eq!(again["started"], false);
    assert_eq!(fixture.stop_unused(), 0);
    assert_eq!(fixture.live(), vec![id]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_an_unknown_document_or_server_does_nothing() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    fixture.close(id, "/work/repo/never-opened.rs");
    // The server may have stopped (limit, crash) before the editor closed its tab.
    fixture.close(LanguageServerId::new(), MAIN_RS);

    assert_eq!(
        fixture.open(ROOT, "rust", MAIN_RS)["server"]["documents"],
        json!([MAIN_RS])
    );
}

#[test]
fn rejects_a_malformed_id_or_a_relative_path() {
    let fixture = fixture();
    let close = |id: &str, path: &str| {
        fixture
            .handlers
            .close_language_document
            .handle(CloseLanguageDocumentCommand {
                server_id: id.to_owned(),
                path: path.to_owned(),
            })
    };

    assert_eq!(
        close("nope", MAIN_RS),
        Err(LanguageError::InvalidId("nope".to_owned()))
    );
    assert_eq!(
        close(&LanguageServerId::new().to_string(), "main.rs"),
        Err(LanguageError::RelativeDocument("main.rs".to_owned()))
    );
}
