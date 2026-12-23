use std::path::Path;
use std::sync::Arc;

use documents::wiring::{DocumentHandlers, DocumentPorts, DocumentStore, local_document_files};
use documents::{
    DocumentDesktop, DocumentError, DocumentReader, DocumentSession, DocumentSessions,
    DocumentView, FolderWatch, ForgetGoneSessionsCommand, ListDocumentsQuery,
    RecordPrintedPathCommand,
};
use files::FileContentView;
use projects::ProjectId;
use sessions::SessionId;
use shared::BroadcastEventBus;
use storage::{Database, block_on_storage};
use test_support::{
    ScratchDir, close_database, fixed_clock, open_migrated_database, reopen_newer_than_app,
    scratch_dir,
};

/// One project whose sessions are all open, or none.
struct Project {
    id: ProjectId,
    open: bool,
}

impl DocumentSessions for Project {
    fn find(&self, _: SessionId) -> Option<DocumentSession> {
        self.open.then(|| DocumentSession {
            project_id: self.id,
            folders: Vec::new(),
            followed_folder: None,
            working: false,
        })
    }

    fn subagent_folder(&self, _: SessionId, _: &str) -> Option<std::path::PathBuf> {
        None
    }

    fn is_kept(&self, _: SessionId, project_id: ProjectId) -> bool {
        assert_eq!(project_id, self.id);
        self.open
    }
}

/// The ports these tests never reach.
struct Unused;

impl DocumentReader for Unused {
    fn read(&self, path: &Path) -> Result<FileContentView, DocumentError> {
        Err(DocumentError::NotFound(path.display().to_string()))
    }
}

impl DocumentDesktop for Unused {
    fn open(&self, path: &Path) -> Result<(), DocumentError> {
        Err(DocumentError::NotFound(path.display().to_string()))
    }

    fn reveal(&self, path: &Path) -> Result<(), DocumentError> {
        self.open(path)
    }
}

impl FolderWatch for Unused {
    fn hold(&self, folder: &Path) -> Result<std::path::PathBuf, DocumentError> {
        Ok(folder.to_path_buf())
    }

    fn let_go(&self, _: &Path) {}

    fn files_in(&self, _: &Path, _: &Path) -> Result<Vec<std::path::PathBuf>, DocumentError> {
        Ok(Vec::new())
    }
}

fn handlers(database: &Database, project: ProjectId, open: bool) -> DocumentHandlers {
    DocumentHandlers::build(DocumentPorts {
        documents: DocumentStore::sqlite(database.pool().clone()),
        sessions: Arc::new(Project { id: project, open }),
        files: local_document_files(None),
        reader: Arc::new(Unused),
        watch: Arc::new(Unused),
        desktop: Arc::new(Unused),
        clock: fixed_clock(1_000),
        events: Arc::new(BroadcastEventBus::default()),
    })
}

/// Saves a project and its session, as their modules would.
fn seed(database: &Database, project: ProjectId, session: SessionId) {
    let pool = database.pool().clone();
    block_on_storage(async move {
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES (?, '/work/app', 'app', 1, 1, 1)",
        )
        .bind(project.to_string())
        .execute(&pool)
        .await
        .expect("project");
        sqlx::query(
            "INSERT INTO sessions (id, project_id, provider, cwd, status, tab_order, created_at,
                                   last_active_at)
             VALUES (?, ?, 'claude', '/work/app', 'running', 0, 1, 1)",
        )
        .bind(session.to_string())
        .bind(project.to_string())
        .execute(&pool)
        .await
        .expect("session");
    });
}

fn click(
    handlers: &DocumentHandlers,
    session: SessionId,
    path: &Path,
) -> Result<DocumentView, DocumentError> {
    handlers
        .record_printed_path
        .handle(&RecordPrintedPathCommand {
            session_id: session.to_string(),
            path: path.display().to_string(),
        })
}

fn list(handlers: &DocumentHandlers, session: SessionId) -> Vec<DocumentView> {
    handlers
        .list_documents
        .handle(&ListDocumentsQuery {
            session_id: session.to_string(),
        })
        .expect("listed")
}

struct Saved {
    data: ScratchDir,
    files: ScratchDir,
    project: ProjectId,
    session: SessionId,
}

/// A database with the documents `names` of one session, recorded in that order, then closed.
fn saved(names: &[String]) -> Saved {
    let saved = Saved {
        data: scratch_dir(),
        files: scratch_dir(),
        project: ProjectId::new(),
        session: SessionId::new(),
    };
    let database = open_migrated_database(saved.data.path());
    seed(&database, saved.project, saved.session);
    let handlers = handlers(&database, saved.project, true);
    for name in names {
        click(&handlers, saved.session, &saved.files.write(name, "x")).expect("recorded");
    }
    drop(handlers);
    close_database(database);
    saved
}

#[test]
fn documents_are_still_there_after_a_restart_the_newest_first() {
    let saved = saved(&["b.png".into(), "a.md".into(), "c.txt".into()]);
    std::fs::remove_file(saved.files.path().join("a.md")).expect("removed");

    let database = open_migrated_database(saved.data.path());
    let listed = list(&handlers(&database, saved.project, true), saved.session);

    let shown: Vec<(&str, bool)> = listed
        .iter()
        .map(|document| (document.name.as_str(), document.missing))
        .collect();
    assert_eq!(
        shown,
        [("c.txt", false), ("a.md", true), ("b.png", false)],
        "a file that is gone says so"
    );
    assert!((listed[0].first_at - 1_000.0).abs() < f64::EPSILON);
    close_database(database);
}

#[test]
fn a_session_keeps_so_many_and_the_oldest_goes() {
    let names: Vec<String> = (0..203).map(|n| format!("{n}.png")).collect();
    let saved = saved(&names);

    let database = open_migrated_database(saved.data.path());
    let listed = list(&handlers(&database, saved.project, true), saved.session);

    assert_eq!(listed.len(), 200);
    assert_eq!(listed[0].name, "202.png");
    assert_eq!(listed[199].name, "3.png");
    close_database(database);
}

#[test]
fn the_documents_of_a_session_that_is_gone_are_deleted() {
    let saved = saved(&["a.png".into()]);
    let database = open_migrated_database(saved.data.path());

    let handlers = handlers(&database, saved.project, false);
    handlers
        .forget_gone_sessions
        .handle(ForgetGoneSessionsCommand)
        .expect("forgotten");

    assert!(list(&handlers, saved.session).is_empty());
    close_database(database);
}

#[test]
fn a_row_of_a_newer_app_is_skipped() {
    let saved = saved(&["a.png".into(), "b.png".into()]);
    let database = open_migrated_database(saved.data.path());
    let pool = database.pool().clone();
    block_on_storage(async move {
        sqlx::query("UPDATE session_documents SET kind = 'hologram' WHERE path LIKE '%a.png'")
            .execute(&pool)
            .await
            .expect("updated");
    });

    let listed = list(&handlers(&database, saved.project, true), saved.session);

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "b.png");
    close_database(database);
}

#[test]
fn a_read_only_database_lists_and_refuses_what_is_new() {
    let saved = saved(&["a.png".into()]);
    let database = reopen_newer_than_app(saved.data.path());
    let handlers = handlers(&database, saved.project, true);

    assert_eq!(list(&handlers, saved.session).len(), 1);
    assert_eq!(
        click(&handlers, saved.session, &saved.files.write("b.png", "x")),
        Err(DocumentError::StorageReadOnly)
    );
    close_database(database);
}
