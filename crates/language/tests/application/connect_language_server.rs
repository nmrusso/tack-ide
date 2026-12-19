use language::{ConnectLanguageServerCommand, LanguageError, LanguageServerId};

use crate::fakes::{ClientEvent, FakeClient, MAIN_RS, ROOT, fixture};

const HELLO: &str = r#"{"jsonrpc":"2.0","method":"hello"}"#;

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_connected_client_receives_the_server_messages() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);

    let client = fixture.connect(id);
    fixture.launcher.server_says(0, HELLO);

    assert_eq!(
        client.events(),
        vec![ClientEvent::Message(HELLO.to_owned())]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn messages_before_any_client_connects_are_dropped() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.launcher.server_says(0, HELLO);

    let client = fixture.connect(id);

    assert!(client.events().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn connecting_again_moves_the_server_to_the_new_client() {
    let fixture = fixture();
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    let old_client = fixture.connect(id);
    let new_client = fixture.connect(id);

    fixture.launcher.server_says(0, HELLO);

    assert!(old_client.events().is_empty());
    assert_eq!(new_client.events().len(), 1);
}

#[test]
fn rejects_an_unknown_server_or_a_malformed_id() {
    let fixture = fixture();
    let connect = |id: &str| {
        fixture.handlers.connect_language_server.handle(
            ConnectLanguageServerCommand {
                server_id: id.to_owned(),
            },
            std::sync::Arc::new(FakeClient::default()),
        )
    };
    let unknown = LanguageServerId::new().to_string();

    assert_eq!(
        connect(&unknown),
        Err(LanguageError::NotRunning(unknown.clone()))
    );
    assert_eq!(
        connect("nope"),
        Err(LanguageError::InvalidId("nope".to_owned()))
    );
}
