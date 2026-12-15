//! Language module (TECHNICAL.md §3.5 Language): starts open-source language servers on demand
//! and bridges their stdio JSON-RPC to the editor (`@codemirror/lsp-client`) over a
//! `tauri::ipc::Channel`.
//!
//! - One server per (root, server): the root is the session's current directory; languages that
//!   share a program (`.ts`/`.tsx`) share its server. It starts when the editor opens the first
//!   document of its language there (`OpenLanguageDocument`); the editor connects its client to
//!   it separately (`ConnectLanguageServer`; connecting again moves it to the new channel).
//! - Its lifetime follows the open documents the editor registers (`OpenLanguageDocument` /
//!   `CloseLanguageDocument`; the bridge never reads `didOpen`/`didClose`): with documents open
//!   it never stops for inactivity; after the last one closes it stops once the grace period
//!   (default 30 s) passes without one being opened again. When the webview (re)loads, every
//!   open document must be opened again within the grace or it is dropped.
//! - At most `max_live` servers run (default 6): the least recently used (last document
//!   open/close, connection or message) stops first. `StopAllLanguageServersHandler` ends them
//!   all and waits; the composition root runs it when the app exits.
//! - The language → server map is configurable (`LanguageConfig::catalog`; defaults from §3.5)
//!   and so is the grace period; `wiring`'s `reading_settings_from` puts the user's choices
//!   (Settings: LSP idle grace, language → command) on top, read on every use
//!   (`LanguageServerPreferences`).
//!   A missing server is reported with its install command; nothing is ever installed.
//! - A server that runs workspace code (`LanguageServerSpec::runs_workspace_code`: rust-analyzer
//!   builds `build.rs`; every server of Settings counts) starts only in a folder the user trusts
//!   (`shared::TrustedRoots`, required by `wiring`); elsewhere opening a document answers
//!   `untrusted`. Trust taken back stops them (`ProjectTrustChanged` →
//!   `StopUntrustedLanguageServers`; TECHNICAL.md §3.5 Folder trust).
//! - Servers run with the environment `wiring` is given (`with_environment`: the app passes the
//!   user's login-shell environment, so `#!/usr/bin/env node` servers find `node`) and are
//!   looked up on its `PATH`.
//! - The bridge passes messages through untouched; it only frames them (`Content-Length`) and
//!   watches the lifecycle: the `initialize` result is remembered so an editor that reconnects
//!   is answered without a second handshake, and stopping sends `shutdown` + `exit` before
//!   ending the process group.
//! - A server that answers faster than the editor reads **waits**: its reader thread stops while
//!   more than a few MiB of messages are unread (`shared::OutputFlow`), so it blocks on its own
//!   output. Stopping it instead would throw away its index (minutes of work for rust-analyzer)
//!   for a page that is only busy, and it would start again into the same burst. Waiting cannot
//!   lock the two up: what the editor sends is queued, never waits for the server, and the page
//!   takes its messages whatever the server does. Stopping the server, its exit, another client
//!   and a page that goes away end the wait.
//! - Handlers are synchronous. Opening blocks (PATH lookup, fork/exec), so its Tauri command
//!   runs it on a blocking thread; the others only enqueue or update memory and are sync
//!   commands (send keeps the order).
//!
//! Contract: the commands/query, the ports, the domain model and types they name, the Tauri
//! commands and `wiring`. `StopUnusedLanguageServersCommand` (the unused-server job's) and
//! `StopUntrustedLanguageServersCommand` (the trust event handler's) are exported only with the
//! `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::close_language_document_command::CloseLanguageDocumentCommand;
pub use application::commands::connect_language_server_command::ConnectLanguageServerCommand;
pub use application::commands::expire_language_documents_command::ExpireLanguageDocumentsCommand;
pub use application::commands::open_language_document_command::OpenLanguageDocumentCommand;
pub use application::commands::send_to_language_server_command::SendToLanguageServerCommand;
pub use application::commands::stop_all_language_servers_command::StopAllLanguageServersCommand;
pub use application::commands::stop_language_server_command::StopLanguageServerCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::stop_untrusted_language_servers_command::StopUntrustedLanguageServersCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::stop_unused_language_servers_command::StopUnusedLanguageServersCommand;
pub use application::mappers::language_server_default_view::LanguageServerDefaultView;
pub use application::ports::language_client::LanguageClient;
pub use application::ports::language_server_launcher::LanguageServerLauncher;
pub use application::ports::language_server_listener::LanguageServerListener;
pub use application::ports::language_server_locator::LanguageServerLocator;
pub use application::ports::language_server_preferences::LanguageServerPreferences;
pub use application::queries::get_language_server_defaults_query::GetLanguageServerDefaultsQuery;
pub use application::queries::list_language_servers_query::ListLanguageServersQuery;
pub use domain::model::language_id::LanguageId;
pub use domain::model::language_server::{LanguageServer, LanguageServerId};
pub use domain::model::language_server_catalog::LanguageServerCatalog;
pub use domain::model::language_server_limits::LanguageServerLimits;
pub use domain::model::language_server_spec::LanguageServerSpec;
pub use domain::types::language_error::LanguageError;
pub use presentation::commands::close_language_document::close_language_document;
pub use presentation::commands::connect_language_server::connect_language_server;
pub use presentation::commands::language_server_defaults::language_server_defaults;
pub use presentation::commands::list_language_servers::list_language_servers;
pub use presentation::commands::open_language_document::open_language_document;
pub use presentation::commands::send_to_language_server::send_to_language_server;
pub use presentation::commands::stop_language_server::stop_language_server;
