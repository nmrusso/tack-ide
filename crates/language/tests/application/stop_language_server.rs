use language::{LanguageError, LanguageServerId, StopLanguageServerCommand};

use crate::fakes::{ClientEvent, Fixture, MAIN_RS, ROOT, fixture, stop_calls};

fn stop(fixture: &Fixture, id: &str) -> Result<(), LanguageError> {
    fixture
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand {
            server_id: id.to_owned(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn asks_the_server_to_shut_down_and_exit_then_ends_its_process() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    stop(&fixture, &id.to_string()).expect("stopped");

    assert_eq!(fixture.launcher.calls(), stop_calls(id));
    assert!(fixture.live().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_editor_sees_only_the_exit_of_a_stopped_server() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    let client = fixture.connect(id);
    stop(&fixture, &id.to_string()).expect("stopped");

    // The answer to the bridge's own `shutdown`, then the process ends.
    fixture
        .launcher
        .server_says(0, r#"{"jsonrpc":"2.0","id":"tack-shutdown","result":null}"#);
    fixture.launcher.server_exits(0, Some(0));

    assert_eq!(client.events(), vec![ClientEvent::Exited(Some(0))]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_stopped_server_starts_again_when_a_document_opens() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    stop(&fixture, &id.to_string()).expect("stopped");

    let again = fixture.open(ROOT, "rust", MAIN_RS);

    assert_eq!(again["started"], true);
    assert_eq!(fixture.launcher.started_servers().len(), 2);
}

#[test]
fn rejects_an_unknown_server_or_a_malformed_id() {
    let fixture = fixture();
    let unknown = LanguageServerId::new().to_string();

    assert_eq!(
        stop(&fixture, &unknown),
        Err(LanguageError::NotFound(unknown.clone()))
    );
    assert_eq!(
        stop(&fixture, "nope"),
        Err(LanguageError::InvalidId("nope".to_owned()))
    );
}
