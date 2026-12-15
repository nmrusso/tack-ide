//! Use cases of the Language module against in-memory fakes of its ports (locator, launcher,
//! editor client).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on unexpected shapes"
)]

mod close_language_document;
mod connect_language_server;
mod expire_language_documents;
mod fakes;
mod folder_trust;
mod known_roots;
mod language_server_defaults;
mod language_server_preferences;
mod lifecycle_lock;
mod list_language_servers;
mod open_language_document;
mod send_to_language_server;
mod server_exit;
mod stop_all_language_servers;
mod stop_language_server;
mod stop_unused_language_servers;
