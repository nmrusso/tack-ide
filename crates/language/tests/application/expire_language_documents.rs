//! The editor reloaded (webview reload): it must open its documents again; those it does not
//! open within the grace are dropped, as if closed then.

use std::time::Duration;

use language::ExpireLanguageDocumentsCommand;
use serde_json::json;

use crate::fakes::{GRACE, LIB_RS, MAIN_RS, ROOT, fixture, stop_calls};

fn reload(fixture: &crate::fakes::Fixture) {
    fixture
        .handlers
        .expire_language_documents
        .handle(ExpireLanguageDocumentsCommand);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn documents_opened_again_after_a_reload_stay_and_the_others_are_dropped() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.open(ROOT, "rust", LIB_RS);

    reload(&fixture);
    fixture.clock.advance(Duration::from_secs(5));
    fixture.open(ROOT, "rust", MAIN_RS);
    fixture.clock.advance(GRACE);
    assert_eq!(fixture.stop_unused(), 0);
    fixture.clock.advance(GRACE * 10);

    assert_eq!(fixture.stop_unused(), 0);
    let view = fixture.open(ROOT, "rust", MAIN_RS);
    assert_eq!(view["server"]["documents"], json!([MAIN_RS]));
    assert_eq!(fixture.live(), vec![id]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_server_whose_documents_are_not_opened_again_stops_after_they_are_dropped() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    reload(&fixture);
    fixture.clock.advance(GRACE);
    // Dropped now: from here it is a server whose last document just closed.
    assert_eq!(fixture.stop_unused(), 0);
    fixture.clock.advance(GRACE);

    assert_eq!(fixture.stop_unused(), 1);
    assert_eq!(fixture.launcher.calls(), stop_calls(id));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_reload_does_not_stop_anything_by_itself() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    reload(&fixture);

    assert_eq!(fixture.stop_unused(), 0);
    assert_eq!(fixture.live(), vec![id]);
}
