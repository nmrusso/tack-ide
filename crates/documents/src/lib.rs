//! Documents module (TECHNICAL.md §3.5 Documents): the files of each session that are there to be
//! read, wherever they are on this machine.
//!
//! - A document is a file for reading, told by its extension (images, Markdown, csv/tsv, text,
//!   and what only the system opens: PDF, office, HTML…). Source code and configuration are not.
//!   It belongs to a session, a subagent's to its session, by its resolved path.
//! - They come from what the CLIs report (`ActivityReported`): the file a Claude tool wrote, and
//!   the files that the last answer of Claude, of a subagent or of Codex names, when they are
//!   there; from what changes in the folder of a Codex session while it works (Codex does not
//!   say what it writes); and from the paths the user clicks in the session's terminal
//!   (`RecordPrintedPath`: any regular file).
//! - Saved in SQLite (`session_documents`), the 200 most recent of each session, until it is gone:
//!   closed and in no saved set (`ForgetGoneSessions`).
//! - **They are what gives access outside a project**: `ReadDocument`, `OpenDocument` and
//!   `RevealDocument` take only a path the session has, still the regular file it was when it was
//!   recorded (a link or a device in its place is refused). Nothing here writes a file. A network
//!   path is never touched, and what the system would run is never opened with it.
//! - A path the mouse only rests on (`PreviewPrintedImage`) gives its picture and nothing else: it
//!   is not recorded, so it gives no access, and what is no image is never given.
//! - Every change is published as `DocumentsChanged` and reaches the UI as `documents-changed`
//!   (`{ sessionId, added }`).
//! - Handlers are synchronous and blocking (SQLite, the disk): Tauri commands run them on a
//!   blocking thread.
//!
//! Contract: the event, the ports, the commands/queries, the views, the domain types the ports
//! name, the Tauri commands and `wiring`. The commands of the event handlers are exported only
//! with the `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

#[cfg(any(test, feature = "test-support"))]
pub use application::commands::follow_codex_folder_command::FollowCodexFolderCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::forget_gone_sessions_command::ForgetGoneSessionsCommand;
pub use application::commands::open_document_command::OpenDocumentCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::record_changed_documents_command::RecordChangedDocumentsCommand;
pub use application::commands::record_printed_path_command::RecordPrintedPathCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::record_reported_documents_command::RecordReportedDocumentsCommand;
pub use application::commands::reveal_document_command::RevealDocumentCommand;
pub use application::mappers::document_kind_view::DocumentKindView;
pub use application::mappers::document_origin_view::DocumentOriginView;
pub use application::mappers::document_view::DocumentView;
pub use application::ports::document_desktop::DocumentDesktop;
pub use application::ports::document_files::DocumentFiles;
pub use application::ports::document_reader::DocumentReader;
pub use application::ports::document_sessions::DocumentSessions;
pub use application::ports::folder_watch::FolderWatch;
pub use application::queries::list_documents_query::ListDocumentsQuery;
pub use application::queries::preview_printed_image_query::PreviewPrintedImageQuery;
pub use application::queries::read_document_query::ReadDocumentQuery;
pub use domain::events::documents_changed::DocumentsChanged;
pub use domain::types::document_error::DocumentError;
pub use domain::types::document_session::DocumentSession;
pub use presentation::commands::list_documents::list_documents;
pub use presentation::commands::open_document::open_document;
pub use presentation::commands::preview_printed_image::preview_printed_image;
pub use presentation::commands::read_document::read_document;
pub use presentation::commands::record_printed_path::record_printed_path;
pub use presentation::commands::reveal_document::reveal_document;
