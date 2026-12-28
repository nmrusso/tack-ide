//! Builds the Documents module: the store (SQLite), the local disk, the adapters onto the Session,
//! Agents and Files modules, the desktop, and every handler. The composition root manages
//! `DocumentHandlers` as Tauri state, registers `ui_events()`, then (once the app is set up)
//! calls `start_event_handlers` with the buses it follows and `forward_events_to_ui`, and
//! `shutdown` at the exit. `DocumentsChanged` is published on the module's own bus (`events()`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), documents can
//! also be kept in memory (`DocumentStore::in_memory`).

use std::path::PathBuf;
use std::sync::Arc;

use agents::wiring::AgentHandlers;
use files::FilesChanged;
use files::wiring::FileHandlers;
use providers::ActivitySource;
use sessions::SessionEvent;
use sessions::wiring::SessionHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::forget_gone_sessions_command::ForgetGoneSessionsCommand;
use crate::application::handlers::follow_codex_folder_handler::FollowCodexFolderHandler;
use crate::application::handlers::forget_gone_sessions_handler::ForgetGoneSessionsHandler;
use crate::application::handlers::list_documents_handler::ListDocumentsHandler;
use crate::application::handlers::open_document_handler::OpenDocumentHandler;
use crate::application::handlers::preview_printed_image_handler::PreviewPrintedImageHandler;
use crate::application::handlers::read_document_handler::ReadDocumentHandler;
use crate::application::handlers::record_changed_documents_handler::RecordChangedDocumentsHandler;
use crate::application::handlers::record_printed_path_handler::RecordPrintedPathHandler;
use crate::application::handlers::record_reported_documents_handler::RecordReportedDocumentsHandler;
use crate::application::handlers::reveal_document_handler::RevealDocumentHandler;
use crate::application::ports::document_desktop::DocumentDesktop;
use crate::application::ports::document_files::DocumentFiles;
use crate::application::ports::document_reader::DocumentReader;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::ports::folder_watch::FolderWatch;
use crate::application::services::document_records::DocumentRecords;
use crate::application::services::file_finder::FileFinder;
use crate::application::services::followed_folders::FollowedFolders;
use crate::domain::events::documents_changed::DocumentsChanged;
use crate::domain::repositories::document_repository::DocumentRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_document_repository::InMemoryDocumentRepository;
use crate::infrastructure::repositories::sqlite_document_repository::SqliteDocumentRepository;
use crate::infrastructure::services::local_document_files::LocalDocumentFiles;
use crate::infrastructure::services::module_document_reader::ModuleDocumentReader;
use crate::infrastructure::services::module_document_sessions::ModuleDocumentSessions;
use crate::infrastructure::services::module_folder_watch::ModuleFolderWatch;
use crate::infrastructure::services::system_document_desktop::SystemDocumentDesktop;
use crate::presentation::event_handlers::{
    on_activity_reported, on_files_changed, on_session_changed, on_session_gone,
};
use crate::presentation::gateways::documents_changed_event::DocumentsChangedEvent;
use crate::presentation::gateways::documents_changed_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands, event handlers).
#[derive(Clone)]
pub struct DocumentHandlers {
    pub list_documents: ListDocumentsHandler,
    pub read_document: ReadDocumentHandler,
    pub record_printed_path: RecordPrintedPathHandler,
    pub preview_printed_image: PreviewPrintedImageHandler,
    pub open_document: OpenDocumentHandler,
    pub reveal_document: RevealDocumentHandler,
    /// A CLI reported something (the Provider module's `ActivityReported`).
    pub record_reported_documents: RecordReportedDocumentsHandler,
    /// Files changed under a watched root (the Files module's `FilesChanged`).
    pub record_changed_documents: RecordChangedDocumentsHandler,
    /// A session changed status or place, or closed (the Session module's events).
    pub follow_codex_folder: FollowCodexFolderHandler,
    /// A session closed or a set changed, and once at the start.
    pub forget_gone_sessions: ForgetGoneSessionsHandler,
    followed: FollowedFolders,
    events: Arc<dyn EventBus<DocumentsChanged>>,
}

/// Where documents are kept.
pub struct DocumentStore(Arc<dyn DocumentRepository>);

impl DocumentStore {
    /// Saved in `pool` (`session_documents`), across restarts.
    pub fn sqlite(pool: SqlitePool) -> Self {
        Self(Arc::new(SqliteDocumentRepository::new(pool)))
    }

    /// In memory only (the application tests).
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory() -> Self {
        Self(Arc::new(InMemoryDocumentRepository::default()))
    }
}

/// Every port of the module (`DocumentHandlers::new` passes the real ones and the module's own
/// bus; the tests pass fakes).
pub struct DocumentPorts {
    pub documents: DocumentStore,
    pub sessions: Arc<dyn DocumentSessions>,
    pub files: Arc<dyn DocumentFiles>,
    pub reader: Arc<dyn DocumentReader>,
    pub watch: Arc<dyn FolderWatch>,
    pub desktop: Arc<dyn DocumentDesktop>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventBus<DocumentsChanged>>,
}

/// The local disk, `~` being `home`.
pub fn local_document_files(home: Option<PathBuf>) -> Arc<dyn DocumentFiles> {
    Arc::new(LocalDocumentFiles::new(files::wiring::file_system(), home))
}

impl DocumentHandlers {
    /// Production: documents are saved in `pool`, belong to the sessions of `sessions` (where
    /// their subagents work comes from `agents`) and are read and followed through `files`;
    /// `~` in a path is `home`. `DocumentsChanged` is published on a bus of the module's own
    /// (`events()`).
    pub fn new(
        pool: SqlitePool,
        sessions: &SessionHandlers,
        agents: &AgentHandlers,
        files: &FileHandlers,
        home: Option<PathBuf>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(DocumentPorts {
            documents: DocumentStore::sqlite(pool),
            sessions: Arc::new(ModuleDocumentSessions::new(
                sessions.clone(),
                agents.clone(),
            )),
            files: local_document_files(home),
            reader: Arc::new(ModuleDocumentReader::new(files.clone())),
            watch: Arc::new(ModuleFolderWatch::new(files.clone())),
            desktop: Arc::new(SystemDocumentDesktop::new(files::wiring::system_revealer())),
            clock,
            events: Arc::new(BroadcastEventBus::<DocumentsChanged>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: DocumentPorts) -> Self {
        let DocumentPorts {
            documents,
            sessions,
            files,
            reader,
            watch,
            desktop,
            clock,
            events,
        } = ports;
        let records = DocumentRecords::new(documents.0, files.clone(), events.clone());
        let finder = FileFinder::new(files.clone());
        let followed = FollowedFolders::new(watch);
        Self {
            list_documents: ListDocumentsHandler::new(records.clone()),
            read_document: ReadDocumentHandler::new(records.clone(), reader.clone()),
            record_printed_path: RecordPrintedPathHandler::new(
                records.clone(),
                sessions.clone(),
                finder.clone(),
                clock.clone(),
            ),
            preview_printed_image: PreviewPrintedImageHandler::new(
                sessions.clone(),
                finder.clone(),
                reader,
            ),
            open_document: OpenDocumentHandler::new(records.clone(), files, desktop.clone()),
            reveal_document: RevealDocumentHandler::new(records.clone(), desktop),
            record_reported_documents: RecordReportedDocumentsHandler::new(
                records.clone(),
                sessions.clone(),
                finder.clone(),
            ),
            record_changed_documents: RecordChangedDocumentsHandler::new(
                records.clone(),
                sessions.clone(),
                followed.clone(),
                finder,
                clock.clone(),
            ),
            follow_codex_folder: FollowCodexFolderHandler::new(
                sessions.clone(),
                followed.clone(),
                clock,
            ),
            forget_gone_sessions: ForgetGoneSessionsHandler::new(records, sessions),
            followed,
            events,
        }
    }

    /// Where `DocumentsChanged` is published (subscribe to follow the documents).
    pub fn events(&self) -> &dyn EventBus<DocumentsChanged> {
        self.events.as_ref()
    }

    /// From now on, what the CLIs report, the changes in the folders of the working Codex
    /// sessions and the sessions that close change the documents. First drops those of the
    /// sessions that went while the app was closed (or whose drop failed). Call once, on the
    /// async runtime's side, with every open session loaded.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        activity: &dyn ActivitySource,
        sessions: &dyn EventBus<SessionEvent>,
        files_changed: &dyn EventBus<FilesChanged>,
    ) -> Result<(), SharedError> {
        if let Err(error) = self.forget_gone_sessions.handle(ForgetGoneSessionsCommand) {
            tracing::warn!(%error, "the documents of the sessions that are gone were kept");
        }
        on_session_changed::start(sessions.subscribe(), self.follow_codex_folder.clone())?;
        on_session_gone::start(sessions.subscribe(), self.forget_gone_sessions.clone())?;
        on_files_changed::start(
            files_changed.subscribe(),
            self.record_changed_documents.clone(),
        )?;
        on_activity_reported::start(activity.subscribe(), self.record_reported_documents.clone())
    }

    /// The app's exit: no folder is followed any more.
    pub fn shutdown(&self) {
        self.followed.let_go_of_all();
    }
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![DocumentsChangedEvent]
}

/// Forwards `DocumentsChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &DocumentHandlers,
) -> Result<(), SharedError> {
    documents_changed_gateway::start(app.clone(), handlers.events.subscribe())
}
