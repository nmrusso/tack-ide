use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use agents::wiring::AgentHandlers;
use documents::wiring::DocumentHandlers;
use documents::{
    DocumentError, DocumentView, ListDocumentsQuery, PreviewPrintedImageQuery, ReadDocumentQuery,
    RecordPrintedPathCommand,
};
use files::FileContentView;
use files::wiring::FileHandlers;
use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use providers::{ActivityReported, ActivitySource, ProviderKindView};
use sessions::wiring::SessionHandlers;
use sessions::{
    ChangeSessionStatusCommand, CloseSessionCommand, CreateSessionCommand,
    InterruptSessionsCommand, ListOpenSessionsQuery, RestoreSessionSetCommand,
    SaveSessionForLaterCommand, SessionOutput, SessionStatus,
};
use settings::wiring::SettingsHandlers;
use shared::{
    BroadcastEventBus, Clock, EventBus, EventSubscription, FixedProcessEnvironment, SessionId,
    SystemClock,
};
use storage::{SqlitePool, block_on_storage};
use terminals::KillAllTerminalsCommand;
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, eventually, fake_program, git, open_migrated_database, scratch_dir,
};

/// Nobody looks at the terminal.
struct Unseen;

impl SessionOutput for Unseen {
    fn send(&self, _: Vec<u8>) {}
}

/// No CLI reports anything.
#[derive(Default)]
struct Silent(BroadcastEventBus<ActivityReported>);

impl ActivitySource for Silent {
    fn subscribe(&self) -> EventSubscription<ActivityReported> {
        self.0.subscribe()
    }
}

struct App {
    pool: SqlitePool,
    terminals: TerminalHandlers,
    sessions: SessionHandlers,
    files: FileHandlers,
    documents: DocumentHandlers,
    session_id: String,
    root: ScratchDir,
    outside: ScratchDir,
    runtime: tokio::runtime::Runtime,
    bin: ScratchDir,
    _data: ScratchDir,
}

impl Drop for App {
    fn drop(&mut self) {
        self.documents.shutdown();
        self.terminals
            .kill_all_terminals
            .handle(KillAllTerminalsCommand);
    }
}

/// The modules of one run of the app.
struct Modules {
    projects: ProjectHandlers,
    terminals: TerminalHandlers,
    sessions: SessionHandlers,
    files: FileHandlers,
    documents: DocumentHandlers,
}

/// The modules as the app wires and starts them, on the database of `pool`, with the CLIs of
/// `bin`.
fn modules(pool: &SqlitePool, bin: &Path, runtime: &tokio::runtime::Runtime) -> Modules {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(pool.clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            bin.display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let sessions = SessionHandlers::new(
        pool.clone(),
        &projects,
        &providers,
        &terminals,
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let agents = AgentHandlers::new(
        sessions.clone(),
        projects.clone(),
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let files = FileHandlers::new();
    let documents = DocumentHandlers::new(pool.clone(), &sessions, &agents, &files, None, clock);
    let _subscribers_run_on = runtime.enter();
    documents
        .start_event_handlers(&Silent::default(), sessions.events(), files.changes())
        .expect("started");
    Modules {
        projects,
        terminals,
        sessions,
        files,
        documents,
    }
}

/// The app, with one Codex session (the fake that waits) running in a
/// project on a git repository that ignores `build/`.
fn start() -> App {
    let bin = scratch_dir();
    fake_program(bin.path(), "codex", "codex-session");
    let root = scratch_dir();
    git(root.path(), &["init", "-q", "-b", "main"]);
    root.write(".gitignore", "build/\n*.tmp.md\n");
    root.folder("docs");
    let data = scratch_dir();
    let database = open_migrated_database(data.path());
    let pool = database.pool().clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let Modules {
        projects,
        terminals,
        sessions,
        files,
        documents,
    } = modules(&pool, bin.path(), &runtime);
    let project_id = projects
        .open_project
        .handle(OpenProjectCommand {
            path: root.path().display().to_string(),
        })
        .expect("project opened")
        .id;
    let session = sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id,
                provider: ProviderKindView::Codex,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            Arc::new(Unseen),
        )
        .expect("created");
    App {
        pool,
        terminals,
        sessions,
        files,
        documents,
        session_id: session.id,
        root,
        outside: scratch_dir(),
        runtime,
        bin,
        _data: data,
    }
}

impl App {
    fn now(&self, status: SessionStatus) {
        self.sessions
            .change_session_status
            .handle(ChangeSessionStatusCommand {
                session_id: SessionId::parse(&self.session_id).expect("id"),
                status,
                terminal_id: None,
            })
            .expect("changed");
    }

    fn list(&self) -> Vec<DocumentView> {
        self.documents
            .list_documents
            .handle(&ListDocumentsQuery {
                session_id: self.session_id.clone(),
            })
            .expect("listed")
    }

    fn names(&self) -> Vec<String> {
        self.list().into_iter().map(|found| found.name).collect()
    }

    fn click(&self, path: &Path) -> Result<DocumentView, DocumentError> {
        self.documents
            .record_printed_path
            .handle(&RecordPrintedPathCommand {
                session_id: self.session_id.clone(),
                path: path.display().to_string(),
            })
    }

    fn hover(&self, path: &Path) -> Result<Option<String>, DocumentError> {
        self.documents
            .preview_printed_image
            .handle(&PreviewPrintedImageQuery {
                session_id: self.session_id.clone(),
                path: path.display().to_string(),
            })
    }

    fn read(&self, path: &str) -> Result<FileContentView, DocumentError> {
        self.documents.read_document.handle(&ReadDocumentQuery {
            session_id: self.session_id.clone(),
            path: path.to_owned(),
        })
    }
}

#[test]
fn a_document_codex_makes_in_its_folder_is_listed_even_when_the_page_reloads() {
    let app = start();
    app.now(SessionStatus::Working);
    app.files.release_page();

    // Written again until it is seen: the watch may start after the first ones.
    let mut round = 0;
    let listed = eventually(TIMEOUT, || {
        round += 1;
        app.root.write("build/ignored.md", format!("{round}"));
        app.root.write("docs/notes.tmp.md", format!("{round}"));
        app.root.write("docs/code.rs", format!("{round}"));
        app.root.write("docs/plan.md", format!("{round}"));
        std::thread::sleep(std::time::Duration::from_millis(100));
        !app.names().is_empty()
    });

    assert!(listed);
    assert_eq!(app.names(), ["plan.md"]);

    app.root.write("made/just/now/shot.png", "x");
    // Not that it is on top: the last write of the plan may be told with it, or after it.
    assert!(
        eventually(TIMEOUT, || app.names().contains(&"shot.png".to_owned())),
        "a file in folders made with it: {:?}",
        app.names()
    );
    assert_eq!(app.names().len(), 2, "{:?}", app.names());
}

#[test]
fn a_file_outside_the_project_is_read_once_it_is_the_sessions_and_never_through_a_link() {
    let app = start();
    let secret = app.outside.write("secret.txt", "secret");
    let shot = app
        .outside
        .write("shot.png", b"\x89PNG\r\n\x1a\n rest of it");
    let shown = |path: &PathBuf| path.display().to_string();
    assert!(matches!(
        app.read(&shown(&secret)),
        Err(DocumentError::NotRecorded(_))
    ));

    let document = app.click(&shot).expect("recorded");
    assert!(matches!(
        app.read(&document.path),
        Ok(FileContentView::Image { data }) if data.starts_with("data:image/png;base64,")
    ));

    fs::remove_file(&shot).expect("removed");
    test_support::unix::symlink(&secret, &shot).expect("link");
    assert!(matches!(
        app.read(&document.path),
        Err(DocumentError::NotAFile(_))
    ));
}

#[test]
fn a_preview_gives_a_real_picture_and_never_a_text_that_is_called_one() {
    let app = start();
    let shot = app
        .outside
        .write("shot.png", b"\x89PNG\r\n\x1a\n rest of it");
    let secret = app.outside.write("secret.txt", "secret");
    let renamed = app.outside.write("renamed.png", "secret");
    let link = app.outside.path().join("link.png");
    test_support::unix::symlink(&secret, &link).expect("link");
    let link_to_renamed = app.outside.path().join("other.png");
    test_support::unix::symlink(&renamed, &link_to_renamed).expect("link");

    let picture = app.hover(&shot).expect("asked").expect("a picture");
    assert!(picture.starts_with("data:image/png;base64,"), "{picture}");
    for path in [&secret, &renamed, &link, &link_to_renamed] {
        assert_eq!(app.hover(path), Ok(None), "{}", path.display());
    }

    assert!(app.list().is_empty());
    assert!(matches!(
        app.read(&shot.display().to_string()),
        Err(DocumentError::NotRecorded(_))
    ));
}

#[test]
fn a_session_saved_for_later_comes_back_with_its_documents_and_a_closed_one_leaves_none() {
    let app = start();
    app.click(&app.outside.write("shot.png", "x"))
        .expect("recorded");
    let set = app
        .sessions
        .save_session_for_later
        .handle(SaveSessionForLaterCommand {
            session_id: app.session_id.clone(),
        })
        .expect("saved for later");
    app.sessions
        .restore_session_set
        .handle(RestoreSessionSetCommand {
            set_id: set.id,
            forget: true,
        })
        .expect("restored");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(app.names(), ["shot.png"]);

    app.sessions
        .close_session
        .handle(CloseSessionCommand {
            session_id: app.session_id.clone(),
        })
        .expect("closed");
    assert!(eventually(TIMEOUT, || app.list().is_empty()));
}

/// The app quits, `damage` happens to the database, and the app starts again: the sessions it
/// then has open, and the names of the documents of the one it had.
fn after_a_restart(app: &App, damage: &'static str) -> (usize, Vec<String>) {
    app.sessions
        .interrupt_sessions
        .handle(InterruptSessionsCommand {});
    let pool = app.pool.clone();
    block_on_storage(async move { sqlx::query(damage).execute(&pool).await }).expect("damaged");
    let next = modules(&app.pool, app.bin.path(), &app.runtime);
    let open = next
        .sessions
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});
    let documents = next
        .documents
        .list_documents
        .handle(&ListDocumentsQuery {
            session_id: app.session_id.clone(),
        })
        .expect("listed");
    (
        open.len(),
        documents.into_iter().map(|found| found.name).collect(),
    )
}

#[test]
fn the_documents_of_a_session_that_could_not_be_loaded_are_kept() {
    for damage in [
        // No session is loaded at all.
        "UPDATE sessions SET name = CAST(x'ff' AS TEXT)",
        // This one is skipped.
        "UPDATE sessions SET tab_order = -1",
    ] {
        let app = start();
        app.click(&app.outside.write("shot.png", "x"))
            .expect("recorded");

        assert_eq!(
            after_a_restart(&app, damage),
            (0, vec!["shot.png".to_owned()]),
            "{damage}"
        );
    }
}
