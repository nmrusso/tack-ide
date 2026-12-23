//! `SqliteSessionRepository` through `wiring` on a temporary database: what a restart of the
//! app finds (TECHNICAL.md §4.2). Terminals are fakes; projects are the real module on the same
//! database (sessions need their project's row).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use projects::wiring::ProjectHandlers;
use projects::{
    ListOpenProjectsQuery, OpenProjectCommand, ProjectId, WorktreeName, WorktreeSettings,
};
use providers::{
    ClaudeEffortView, ClaudePermissionModeView, CodexApprovalView, CodexSandboxView,
    LaunchOptionsView, ProviderKind, ProviderKindView,
};
use serde_json::json;
use sessions::wiring::{SessionHandlers, SessionPorts, SessionStore};
use sessions::{
    BindProviderSessionCommand, ChangeSessionStatusCommand, CloseSessionCommand,
    CreateSessionCommand, DiscardRestorableSessionsCommand, InterruptSessionsCommand,
    ListOpenSessionsQuery, ListRestorableSessionsQuery, ProjectLocation, ProjectRoots,
    ProjectWorktrees, ProviderSessionDiscovery, RenameSessionCommand, ReorderSessionsCommand,
    ReportSessionActivityCommand, ReportedActivity, RestoreSessionCommand, SessionActivity,
    SessionError, SessionEvent, SessionId, SessionLaunch, SessionOutput, SessionStatus,
    SessionTerminals, SessionView, TerminalRef, TrackSessionOutputCommand, WaitReason,
    WorktreeKind,
};
use shared::{BroadcastEventBus, Clock, FixedClock, Timestamp};
use sqlx::Row;
use storage::{Database, block_on_storage};
use test_support::{
    ScratchDir, close_database, open_migrated_database, reopen_newer_than_app, scratch_dir,
};

use crate::support::logged;

/// Terminals `t1`, `t2`… that start (or fail once, when told to) and do nothing else.
#[derive(Default)]
struct FakeTerminals {
    started: Mutex<usize>,
    /// `SessionLaunch::conversation_seen` of each start.
    conversations_seen: Mutex<Vec<bool>>,
    fail_next_start: Mutex<Option<String>>,
    /// What every terminal printed so far (`None`: unknown).
    printed: Mutex<Option<u64>>,
}

impl SessionTerminals for FakeTerminals {
    fn start(
        &self,
        launch: &SessionLaunch,
        _output: Arc<dyn SessionOutput>,
    ) -> Result<TerminalRef, SessionError> {
        let planned = self.fail_next_start.lock().expect("lock").take();
        if let Some(reason) = planned {
            return Err(SessionError::launch_failed(
                sessions::LaunchFailure::spawn_failed(reason),
            ));
        }
        self.conversations_seen
            .lock()
            .expect("lock")
            .push(launch.conversation_seen);
        let mut started = self.started.lock().expect("lock");
        *started += 1;
        Ok(TerminalRef::new(format!("t{started}")))
    }

    fn write(&self, _terminal: &TerminalRef, _data: &str) -> Result<(), SessionError> {
        Ok(())
    }

    fn stop(&self, _terminal: &TerminalRef) -> Result<(), SessionError> {
        Ok(())
    }

    fn output_bytes(&self, _terminal: &TerminalRef) -> Option<u64> {
        *self.printed.lock().expect("lock")
    }

    fn current_directory(&self, _terminal: &TerminalRef) -> Option<PathBuf> {
        None
    }

    fn process_id(&self, _terminal: &TerminalRef) -> Option<u32> {
        None
    }
}

/// The open projects, from the real Project module.
struct OpenProjectRoots(ProjectHandlers);

impl ProjectRoots for OpenProjectRoots {
    fn open_project_root(&self, project_id: ProjectId) -> Option<PathBuf> {
        self.project(project_id).map(|project| project.root)
    }

    fn project(&self, project_id: ProjectId) -> Option<ProjectLocation> {
        self.0
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .find(|project| project.id == project_id.to_string())
            .map(|project| ProjectLocation {
                name: project.name,
                root: PathBuf::from(project.root),
                is_open: true,
            })
    }

    fn root_exists(&self, root: &Path) -> bool {
        root.is_dir()
    }

    fn reopen_project(&self, root: &Path) -> Result<ProjectId, SessionError> {
        Err(SessionError::ProjectNotOpen(root.display().to_string()))
    }
}

/// The worktrees of every project: the main one at `root` and the linked one at `linked`.
struct OneLinkedWorktree {
    root: PathBuf,
    linked: PathBuf,
}

impl ProjectWorktrees for OneLinkedWorktree {
    fn worktree_containing(&self, _project_id: ProjectId, paths: &[PathBuf]) -> Option<PathBuf> {
        paths.iter().rev().find_map(|path| {
            [&self.linked, &self.root]
                .into_iter()
                .find(|worktree| path.starts_with(worktree))
                .cloned()
        })
    }

    fn kind_of(&self, _project_id: ProjectId, worktree: &Path) -> WorktreeKind {
        if worktree == self.linked {
            WorktreeKind::Linked
        } else {
            WorktreeKind::Main
        }
    }

    fn settings(&self, _project_id: ProjectId) -> Option<WorktreeSettings> {
        None
    }

    fn create(
        &self,
        _project_id: ProjectId,
        _name: &WorktreeName,
    ) -> Result<Option<PathBuf>, SessionError> {
        Ok(None)
    }
}

/// Finds the id it was given, once.
#[derive(Default)]
struct FakeDiscovery(Mutex<Option<String>>);

impl ProviderSessionDiscovery for FakeDiscovery {
    fn wait_for(
        &self,
        _provider: ProviderKind,
        _cwd: &Path,
        _started_after: Timestamp,
        _exclude: &[String],
    ) -> Option<String> {
        self.0.lock().expect("lock").take()
    }
}

struct NoOutput;

impl SessionOutput for NoOutput {
    fn send(&self, _chunk: Vec<u8>) {}
}

/// One run of the app on a database: projects and sessions loaded from it.
pub(crate) struct Run {
    pub(crate) clock: Arc<FixedClock>,
    pub(crate) projects: ProjectHandlers,
    terminals: Arc<FakeTerminals>,
    discovery: Arc<FakeDiscovery>,
    pub(crate) sessions: SessionHandlers,
}

impl Run {
    pub(crate) fn start(database: &Database, at: i64) -> Self {
        Self::start_with_roots(database, at, |projects| {
            Arc::new(OpenProjectRoots(projects.clone()))
        })
    }

    /// A run whose sessions' projects have the main worktree `root` and the linked one
    /// `linked`.
    fn start_in_worktrees(database: &Database, at: i64, root: &Path, linked: &Path) -> Self {
        let worktrees = Arc::new(OneLinkedWorktree {
            root: root.to_path_buf(),
            linked: linked.to_path_buf(),
        });
        Self::start_with(
            database,
            at,
            |projects| Arc::new(OpenProjectRoots(projects.clone())),
            Some(worktrees),
        )
    }

    /// A run whose sessions find their projects' roots in `roots` (given the Project module).
    fn start_with_roots(
        database: &Database,
        at: i64,
        roots: impl FnOnce(&ProjectHandlers) -> Arc<dyn ProjectRoots>,
    ) -> Self {
        Self::start_with(database, at, roots, None)
    }

    /// `start_with_roots`, with the projects' worktrees of `worktrees` (`None`: none known).
    fn start_with(
        database: &Database,
        at: i64,
        roots: impl FnOnce(&ProjectHandlers) -> Arc<dyn ProjectRoots>,
        worktrees: Option<Arc<dyn ProjectWorktrees>>,
    ) -> Self {
        let clock = Arc::new(FixedClock::new(Timestamp::from_millis(at)));
        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let terminals = Arc::new(FakeTerminals::default());
        let discovery = Arc::new(FakeDiscovery::default());
        let ports = SessionPorts {
            store: SessionStore::sqlite(database.pool().clone()),
            ..SessionPorts::in_memory(
                roots(&projects),
                terminals.clone(),
                discovery.clone(),
                clock.clone(),
                Arc::new(BroadcastEventBus::<SessionEvent>::default()),
            )
        };
        let sessions = SessionHandlers::build(match worktrees {
            Some(worktrees) => SessionPorts { worktrees, ..ports },
            None => ports,
        });
        Self {
            clock,
            projects,
            terminals,
            discovery,
            sessions,
        }
    }

    /// Whether each session launched in this run was launched as one with a conversation.
    pub(crate) fn seen_at_launch(&self) -> Vec<bool> {
        self.terminals
            .conversations_seen
            .lock()
            .expect("lock")
            .clone()
    }

    pub(crate) fn open_project(&self, root: &Path) -> String {
        self.projects
            .open_project
            .handle(OpenProjectCommand {
                path: root.display().to_string(),
            })
            .expect("project opened")
            .id
    }

    pub(crate) fn create(&self, project_id: &str, name: &str) -> Result<SessionView, SessionError> {
        self.clock.advance(Duration::from_secs(1));
        self.sessions.create_session.handle(
            CreateSessionCommand {
                project_id: project_id.to_owned(),
                provider: ProviderKindView::Claude,
                name: Some(name.to_owned()),
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            Arc::new(NoOutput),
        )
    }

    fn exit(&self, session: &SessionView, terminal: &str, code: u32) {
        self.clock.advance(Duration::from_secs(1));
        self.sessions
            .change_session_status
            .handle(ChangeSessionStatusCommand {
                session_id: SessionId::parse(&session.id).expect("uuid"),
                status: SessionStatus::Exited { code },
                terminal_id: Some(terminal.to_owned()),
            })
            .expect("exit reported");
    }

    /// Every terminal has printed `bytes` so far; the output-activity job ticks now.
    fn printed(&self, bytes: u64) {
        *self.terminals.printed.lock().expect("lock") = Some(bytes);
        self.sessions
            .track_session_output
            .handle(TrackSessionOutputCommand {});
    }

    fn close(&self, session: &SessionView) -> Result<(), SessionError> {
        self.sessions.close_session.handle(CloseSessionCommand {
            session_id: session.id.clone(),
        })
    }

    pub(crate) fn open_sessions(&self) -> Vec<SessionView> {
        self.sessions
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
    }

    /// `(id, restorable)` of each session offered for restore.
    fn restorable(&self) -> Vec<(String, bool)> {
        self.sessions
            .list_restorable_sessions
            .handle(ListRestorableSessionsQuery {})
            .into_iter()
            .map(|view| (view.id, view.restorable))
            .collect()
    }

    pub(crate) fn restore(&self, session: &SessionView) -> Result<SessionView, SessionError> {
        self.clock.advance(Duration::from_secs(1));
        self.sessions.restore_session.handle(
            RestoreSessionCommand {
                session_id: session.id.clone(),
                cols: 80,
                rows: 24,
            },
            Arc::new(NoOutput),
        )
    }

    fn discard(&self, session: &SessionView) -> Result<(), SessionError> {
        self.sessions
            .discard_restorable_sessions
            .handle(DiscardRestorableSessionsCommand {
                session_ids: vec![session.id.clone()],
            })
    }
}

fn status(session: &SessionView) -> serde_json::Value {
    serde_json::to_value(&session.status).expect("json")
}

/// `(status, created_at, last_active_at, closed_at)` of the row of `id`.
fn row(database: &Database, id: &str) -> (String, i64, i64, Option<i64>) {
    let row = block_on_storage({
        let pool = database.pool().clone();
        let id = id.to_owned();
        async move {
            sqlx::query(
                "SELECT status, created_at, last_active_at, closed_at FROM sessions WHERE id = ?",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
        }
    })
    .expect("row");
    (row.get(0), row.get(1), row.get(2), row.get(3))
}

fn execute(database: &Database, sql: &'static str, project_id: &str) {
    block_on_storage({
        let pool = database.pool().clone();
        let project_id = project_id.to_owned();
        async move { sqlx::query(sql).bind(project_id).execute(&pool).await }
    })
    .expect("statement");
}

pub(crate) struct Fixture {
    data: ScratchDir,
    pub(crate) root: ScratchDir,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        Self {
            data: scratch_dir(),
            root: scratch_dir(),
        }
    }

    /// The folder of the database.
    pub(crate) fn data_dir(&self) -> &Path {
        self.data.path()
    }
}

#[test]
fn quitting_the_app_leaves_a_running_session_open_and_it_comes_back_interrupted() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let created = run.create(&project_id, "Fix login").expect("created");
    assert_eq!(status(&created), json!({ "state": "running" }));
    drop(run);
    assert_eq!(
        row(&database, &created.id),
        ("running".to_owned(), 2_000, 2_000, None),
        "quitting closes nothing"
    );
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();

    assert_eq!(open.len(), 1);
    let restored = &open[0];
    assert_eq!(status(restored), json!({ "state": "interrupted" }));
    assert_eq!(restored.id, created.id);
    assert_eq!(restored.project_id, project_id);
    assert_eq!(restored.name.as_deref(), Some("Fix login"));
    assert_eq!(restored.cwd, created.cwd);
    assert_eq!(restored.provider_session_id, created.provider_session_id);
    assert!(restored.provider_session_id.is_some());
    assert_eq!(restored.tab_order, created.tab_order);
}

#[test]
fn exited_and_failed_sessions_come_back_with_their_code_and_message() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let exited = run.create(&project_id, "Exits").expect("created");
    run.exit(&exited, "t1", 3);
    *run.terminals.fail_next_start.lock().expect("lock") = Some("no claude".to_owned());
    let failed = run.create(&project_id, "Fails").expect("created, failed");
    drop(run);

    let run = Run::start(&database, 90_000);
    let statuses: Vec<_> = run.open_sessions().iter().map(status).collect();

    assert_eq!(
        statuses,
        [
            json!({ "state": "exited", "code": 3 }),
            json!({ "state": "failed", "failure": { "kind": "spawnFailed", "reason": "no claude" } }),
        ]
    );
    assert_eq!(
        row(&database, &exited.id).2,
        3_000,
        "last activity: its exit"
    );
    assert_eq!(row(&database, &failed.id).0, "failed");
}

#[test]
fn a_session_the_user_closed_keeps_its_row_but_is_not_open_again() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let closed = run.create(&project_id, "Done").expect("created");
    let kept = run.create(&project_id, "Kept").expect("created");
    run.clock.advance(Duration::from_secs(1));
    run.close(&closed).expect("closed");
    drop(run);

    let run = Run::start(&database, 90_000);

    let open: Vec<String> = run.open_sessions().into_iter().map(|s| s.id).collect();
    assert_eq!(open, [kept.id]);
    assert_eq!(row(&database, &closed.id).3, Some(4_000));
}

#[test]
fn names_and_tab_order_survive_a_restart() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let first = run.create(&project_id, "First").expect("created");
    let second = run.create(&project_id, "Second").expect("created");
    let third = run.create(&project_id, "Third").expect("created");
    run.sessions
        .rename_session
        .handle(RenameSessionCommand {
            session_id: second.id.clone(),
            name: "Renamed".to_owned(),
        })
        .expect("renamed");
    run.sessions
        .reorder_sessions
        .handle(ReorderSessionsCommand {
            session_ids: vec![third.id, first.id, second.id],
        })
        .expect("reordered");
    drop(run);

    let run = Run::start(&database, 90_000);
    let names: Vec<String> = run
        .open_sessions()
        .into_iter()
        .filter_map(|session| session.name)
        .collect();

    assert_eq!(names, ["Third", "First", "Renamed"]);
}

#[test]
fn a_new_session_after_a_restart_goes_after_the_restored_tabs() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    run.create(&project_id, "Before").expect("created");
    drop(run);

    let run = Run::start(&database, 90_000);
    let after = run.create(&project_id, "After").expect("created");

    assert_eq!(after.tab_order, 1);
    assert_eq!(status(&after), json!({ "state": "running" }));
}

#[test]
fn a_row_with_an_unknown_status_is_read_as_interrupted_and_one_with_an_unknown_provider_is_skipped()
{
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    drop(run);
    execute(
        &database,
        "INSERT INTO sessions (id, project_id, provider, name, cwd, status, tab_order,
                               created_at, last_active_at)
         VALUES ('0191d2c4-0000-7000-8000-000000000001', ?, 'claude', 'From the future', '/w',
                 'thinking', 0, 1, 1)",
        &project_id,
    );
    execute(
        &database,
        "INSERT INTO sessions (id, project_id, provider, name, cwd, status, tab_order,
                               created_at, last_active_at)
         VALUES ('0191d2c4-0000-7000-8000-000000000002', ?, 'gemini', 'Unknown CLI', '/w',
                 'running', 1, 1, 1)",
        &project_id,
    );

    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();

    assert_eq!(open.len(), 1);
    assert_eq!(open[0].name.as_deref(), Some("From the future"));
    assert_eq!(status(&open[0]), json!({ "state": "interrupted" }));
}

#[test]
fn launch_options_survive_a_restart_and_a_row_of_an_older_app_reads_with_the_defaults() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let options = LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::Plan,
        model: Some("sonnet".to_owned()),
        effort: Some(ClaudeEffortView::High),
        extra_args: vec!["--verbose".to_owned()],
    };
    run.clock.advance(Duration::from_secs(1));
    let created = run
        .sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: project_id.clone(),
                provider: ProviderKindView::Claude,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: Some(options.clone()),
            },
            Arc::new(NoOutput),
        )
        .expect("created");
    drop(run);
    execute(
        &database,
        "INSERT INTO sessions (id, project_id, provider, name, cwd, status, failure_message,
                               tab_order, created_at, last_active_at)
         VALUES ('0191d2c4-0000-7000-8000-000000000003', ?, 'codex', NULL, '/w', 'failed',
                 'the session could not start: no codex', 1, 1, 1)",
        &project_id,
    );

    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();

    assert_eq!(open.len(), 2);
    assert_eq!(open[0].id, created.id);
    assert_eq!(open[0].launch_options, options);
    assert_eq!(open[0].name.as_deref(), Some("Claude 1"));
    let older = serde_json::to_value(&open[1]).expect("json");
    assert_eq!(
        older["launchOptions"],
        json!({ "provider": "codex", "sandbox": null, "approval": null, "model": null,
                "bypassApprovalsAndSandbox": false, "extraArgs": [] })
    );
    assert_eq!(
        older["status"],
        json!({ "state": "failed", "failure": {
            "kind": "spawnFailed", "reason": "the session could not start: no codex" } })
    );
}

#[test]
fn a_database_newer_than_the_app_lists_the_sessions_but_refuses_every_change() {
    let fixture = Fixture::new();
    let data = fixture.data_dir();
    let database = open_migrated_database(data);
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let created = run.create(&project_id, "Fix login").expect("created");
    drop(run);
    close_database(database);

    let database = reopen_newer_than_app(data);
    let run = Run::start(&database, 90_000);

    assert_eq!(run.open_sessions().len(), 1);
    assert_eq!(
        run.create(&project_id, "Another").map(|_| ()),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(
        run.sessions
            .rename_session
            .handle(RenameSessionCommand {
                session_id: created.id.clone(),
                name: "Renamed".to_owned(),
            })
            .map(|_| ()),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(run.close(&created), Err(SessionError::StorageReadOnly));
    let open = run.open_sessions();
    assert_eq!(open.len(), 1, "nothing changed in memory");
    assert_eq!(open[0].name.as_deref(), Some("Fix login"));
    assert_eq!(
        *run.terminals.started.lock().expect("lock"),
        0,
        "nothing started"
    );
    assert_eq!(row(&database, &created.id).0, "running");
}

#[test]
fn the_sessions_left_open_are_offered_after_a_restart_and_restored_or_discarded_for_good() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let kept = run.create(&project_id, "Kept").expect("created");
    let dropped = run.create(&project_id, "Dropped").expect("created");
    assert!(
        run.restorable().is_empty(),
        "nothing to restore in the run that made them"
    );
    drop(run);

    let run = Run::start(&database, 90_000);
    assert_eq!(
        run.restorable(),
        [(kept.id.clone(), true), (dropped.id.clone(), true)]
    );
    let restored = run.restore(&kept).expect("restored");
    run.discard(&dropped).expect("discarded");

    assert_eq!(status(&restored), json!({ "state": "running" }));
    assert_eq!(row(&database, &kept.id).0, "running");
    assert_eq!(
        row(&database, &dropped.id).3,
        Some(91_000),
        "closed as by the user"
    );
    assert!(run.restorable().is_empty());
    drop(run);

    let run = Run::start(&database, 200_000);
    let open: Vec<String> = run
        .open_sessions()
        .into_iter()
        .map(|view| view.id)
        .collect();
    assert_eq!(open, std::slice::from_ref(&kept.id));
    assert_eq!(run.restorable(), [(kept.id, true)]);
}

#[test]
fn quitting_saves_live_sessions_interrupted_even_when_their_terminals_report_an_exit_after() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let created = run.create(&project_id, "Fix login").expect("created");

    assert_eq!(
        run.sessions
            .interrupt_sessions
            .handle(InterruptSessionsCommand),
        1
    );
    run.exit(&created, "t1", 1);

    assert_eq!(row(&database, &created.id).0, "interrupted");
    drop(run);
    let run = Run::start(&database, 90_000);
    assert_eq!(
        status(&run.open_sessions()[0]),
        json!({ "state": "interrupted" })
    );
    assert_eq!(run.restorable(), [(created.id, true)]);
}

#[test]
fn a_codex_id_bound_in_one_run_makes_the_session_restorable_in_the_next() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let bound = run
        .sessions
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
            Arc::new(NoOutput),
        )
        .expect("created");
    *run.discovery.0.lock().expect("lock") = Some("rollout-id".to_owned());
    run.sessions
        .bind_provider_session
        .handle(BindProviderSessionCommand {
            session_id: SessionId::parse(&bound.id).expect("uuid"),
        })
        .expect("bound");
    drop(run);

    let run = Run::start(&database, 90_000);

    assert_eq!(
        run.open_sessions()[0].provider_session_id.as_deref(),
        Some("rollout-id")
    );
    assert_eq!(run.restorable(), [(bound.id, true)]);
}

#[test]
fn a_database_newer_than_the_app_offers_the_sessions_but_restores_and_discards_none() {
    let fixture = Fixture::new();
    let data = fixture.data_dir();
    let database = open_migrated_database(data);
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let created = run.create(&project_id, "Fix login").expect("created");
    drop(run);
    close_database(database);

    let database = reopen_newer_than_app(data);
    let run = Run::start(&database, 90_000);

    assert_eq!(run.restorable(), [(created.id.clone(), true)]);
    assert_eq!(
        run.restore(&created).map(|_| ()),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(run.discard(&created), Err(SessionError::StorageReadOnly));
    assert_eq!(*run.terminals.started.lock().expect("lock"), 0);
    assert_eq!(run.restorable().len(), 1, "nothing changed");
}

#[test]
fn a_session_saved_while_its_agent_worked_waited_or_idled_comes_back_interrupted() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let activities = [
        ("working", SessionActivity::Working),
        ("waiting", SessionActivity::Waiting(WaitReason::Permission)),
        ("idle", SessionActivity::Idle),
    ];
    let mut created = Vec::new();
    for (state, activity) in activities {
        let session = run.create(&project_id, state).expect("created");
        run.sessions
            .report_session_activity
            .handle(ReportSessionActivityCommand {
                report: ReportedActivity {
                    session_id: SessionId::parse(&session.id).expect("id"),
                    provider_session_id: None,
                    cwd: None,
                    at: run.clock.now(),
                    fired: None,
                    tool: None,
                    activity,
                },
            })
            .expect("reported");
        assert_eq!(row(&database, &session.id).0, state, "saved as its state");
        created.push(session.id);
    }
    drop(run);

    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();

    assert_eq!(
        open.iter().map(|view| view.id.clone()).collect::<Vec<_>>(),
        created
    );
    for view in &open {
        assert_eq!(
            status(view),
            json!({ "state": "interrupted" }),
            "{:?}",
            view.name
        );
    }
    assert_eq!(run.restorable().len(), 3);
}

#[test]
fn the_cli_session_id_its_cli_reports_is_saved_and_resumed_after_a_restart() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "cleared").expect("created");
    run.sessions
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: Some("after-clear".to_owned()),
                cwd: None,
                at: run.clock.now(),
                fired: None,
                tool: None,
                activity: SessionActivity::Started,
            },
        })
        .expect("reported");
    drop(run);

    let run = Run::start(&database, 90_000);

    assert_eq!(
        run.open_sessions()[0].provider_session_id.as_deref(),
        Some("after-clear")
    );
}

#[test]
fn a_session_its_agent_had_moved_into_a_worktree_comes_back_at_its_launch_folder() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "moved").expect("created");
    let worktree = fixture.root.path().join(".claude/worktrees/ABC-1");
    run.sessions
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: session.provider_session_id.clone(),
                cwd: Some(worktree.clone()),
                at: run.clock.now(),
                fired: None,
                tool: Some("Bash".to_owned()),
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
    let location = |run: &Run| {
        serde_json::to_value(
            run.sessions
                .session_location
                .handle(sessions::SessionLocationQuery {
                    session_id: session.id.clone(),
                })
                .expect("located"),
        )
        .expect("json")
    };
    assert_eq!(location(&run)["cwd"], json!(worktree.display().to_string()));
    drop(run);

    let run = Run::start(&database, 90_000);

    let restored = location(&run);
    assert_eq!(restored["cwd"], json!(session.cwd));
    assert_eq!(restored["source"], json!({ "kind": "restored" }));
    assert_eq!(run.open_sessions()[0].active_worktree, None);
}

/// `session`'s main agent reports working in `cwd`.
fn report_in(run: &Run, session: &SessionView, cwd: &Path) {
    run.clock.advance(Duration::from_secs(1));
    run.sessions
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: session.provider_session_id.clone(),
                cwd: Some(cwd.to_path_buf()),
                at: run.clock.now(),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
}

#[test]
fn the_worktree_a_session_works_in_survives_a_restart_and_goes_when_it_closes() {
    // Its hooks report the main checkout again after the worktree; the app restarts.
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let root = fixture.root.path().to_path_buf();
    let linked = root.join(".claude/worktrees/ABC-123");
    let run = Run::start_in_worktrees(&database, 1_000, &root, &linked);
    let project_id = run.open_project(&root);
    let session = run.create(&project_id, "pull request").expect("created");
    report_in(&run, &session, &linked);
    report_in(&run, &session, &root);
    let linked_text = linked.display().to_string();
    assert_eq!(
        stored(&database, &session.id, "work_worktree"),
        Some(linked_text.clone())
    );
    drop(run);

    let run = Run::start(&database, 90_000);

    let open = run.open_sessions();
    assert_eq!(open[0].work_worktree, Some(linked_text.clone()));
    assert_eq!(open[0].active_worktree, None, "back at its launch folder");
    let resumed = run.restore(&open[0]).expect("resumed");
    assert_eq!(resumed.work_worktree, Some(linked_text));
    run.close(&resumed).expect("closed");
    assert_eq!(stored(&database, &session.id, "work_worktree"), None);
}

/// `session`'s CLI reports `activity` of `cli_session`.
pub(crate) fn report(run: &Run, id: &str, cli_session: Option<&str>, activity: SessionActivity) {
    run.clock.advance(Duration::from_secs(1));
    run.sessions
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(id).expect("id"),
                provider_session_id: cli_session.map(str::to_owned),
                cwd: None,
                at: run.clock.now(),
                fired: None,
                tool: None,
                activity,
            },
        })
        .expect("reported");
}

#[test]
fn the_conversation_seen_in_a_session_is_saved_and_a_cleared_one_is_not() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let written = run.create(&project_id, "written").expect("created");
    let cleared = run.create(&project_id, "cleared").expect("created");
    for session in [&written, &cleared] {
        let own = session.provider_session_id.as_deref();
        report(&run, &session.id, own, SessionActivity::Working);
    }
    report(
        &run,
        &cleared.id,
        Some("after-clear"),
        SessionActivity::Started,
    );
    drop(run);

    let run = Run::start(&database, 90_000);
    for session in run.open_sessions() {
        run.restore(&session).expect("resumed");
    }

    assert_eq!(run.seen_at_launch(), [true, false]);
}

#[test]
fn a_session_an_older_app_saved_has_no_conversation_seen() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    drop(run);
    // As it inserted it: without the column.
    execute(
        &database,
        "INSERT INTO sessions (id, project_id, provider, name, cwd, provider_session_id, status,
                               tab_order, created_at, last_active_at)
         VALUES ('0191d2c4-0000-7000-8000-000000000009', ?, 'claude', 'Old', '/w',
                 '01890a5d-ac96-774b-bcce-b302099a8057', 'idle', 0, 1, 900)",
        &project_id,
    );

    let run = Run::start(&database, 90_000);
    run.restore(&run.open_sessions()[0]).expect("resumed");

    assert_eq!(run.seen_at_launch(), [false]);
}

fn execute_plain(database: &Database, sql: &'static str) {
    block_on_storage({
        let pool = database.pool().clone();
        async move { sqlx::query(sql).execute(&pool).await }
    })
    .expect("statement");
}

#[test]
fn a_failed_save_keeps_the_database_error_in_the_cause_chain() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    execute_plain(
        &database,
        "CREATE TRIGGER refuse_sessions BEFORE INSERT ON sessions
         BEGIN SELECT RAISE(ABORT, 'disk on fire'); END",
    );

    let failed = run
        .create(&project_id, "Fix login")
        .expect_err("the insert is refused");

    assert!(matches!(failed, SessionError::Storage(_)), "{failed:?}");
    let mut chain = Vec::new();
    let mut next = std::error::Error::source(&failed);
    while let Some(cause) = next {
        chain.push(cause);
        next = cause.source();
    }
    assert!(
        chain
            .iter()
            .any(|cause| cause.downcast_ref::<sqlx::Error>().is_some()),
        "{chain:?}"
    );
    let reported = sessions::SessionCommandError::from(failed);
    assert!(
        reported.message.contains("disk on fire"),
        "{}",
        reported.message
    );
}

#[test]
fn a_corrupt_row_is_skipped_with_the_typed_reason_it_cannot_be_read() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    drop(run);
    execute(
        &database,
        "INSERT INTO sessions (id, project_id, provider, name, cwd, status, tab_order,
                               created_at, last_active_at)
         VALUES ('0191d2c4-0000-7000-8000-000000000003', ?, 'claude', 'Corrupt', '/w',
                 'running', -1, 1, 1)",
        &project_id,
    );

    let mut open = Vec::new();
    let log = logged(|| open = Run::start(&database, 90_000).open_sessions());

    assert!(open.is_empty(), "{open:?}");
    let warning = log
        .lines()
        .find(|line| line.contains("skipping an unreadable session row"))
        .unwrap_or_else(|| panic!("no warning in: {log}"));
    assert!(
        warning.contains("0191d2c4-0000-7000-8000-000000000003"),
        "{warning}"
    );
    assert!(
        warning.contains("the tab order -1 is out of range"),
        "{warning}"
    );
}

/// The `column` of the `sessions` row of `id`, as stored.
fn stored(database: &Database, id: &str, column: &'static str) -> Option<String> {
    let sql = match column {
        "launch_options" => "SELECT launch_options FROM sessions WHERE id = ?",
        "failure_message" => "SELECT failure_message FROM sessions WHERE id = ?",
        "work_worktree" => "SELECT work_worktree FROM sessions WHERE id = ?",
        other => panic!("no column {other} here"),
    };
    block_on_storage({
        let pool = database.pool().clone();
        let id = id.to_owned();
        async move { sqlx::query(sql).bind(id).fetch_one(&pool).await }
    })
    .expect("row")
    .get(0)
}

fn create_with(
    run: &Run,
    project_id: &str,
    provider: ProviderKindView,
    options: LaunchOptionsView,
) -> SessionView {
    run.clock.advance(Duration::from_secs(1));
    run.sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: project_id.to_owned(),
                provider,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: Some(options),
            },
            Arc::new(NoOutput),
        )
        .expect("created")
}

#[test]
fn launch_options_and_failures_are_stored_as_this_golden_json_and_read_back() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let claude_options = LaunchOptionsView::Claude {
        permission_mode: ClaudePermissionModeView::AcceptEdits,
        model: Some("sonnet".to_owned()),
        effort: Some(ClaudeEffortView::Xhigh),
        extra_args: vec!["--verbose".to_owned()],
    };
    let codex_options = LaunchOptionsView::Codex {
        sandbox: Some(CodexSandboxView::WorkspaceWrite),
        approval: Some(CodexApprovalView::OnRequest),
        model: None,
        bypass_approvals_and_sandbox: false,
        extra_args: Vec::new(),
    };
    let claude = create_with(
        &run,
        &project_id,
        ProviderKindView::Claude,
        claude_options.clone(),
    );
    let codex = create_with(
        &run,
        &project_id,
        ProviderKindView::Codex,
        codex_options.clone(),
    );
    *run.terminals.fail_next_start.lock().expect("lock") = Some("no claude".to_owned());
    let failed = run.create(&project_id, "Fails").expect("created, failed");

    assert_eq!(
        stored(&database, &claude.id, "launch_options").as_deref(),
        Some(
            r#"{"version":1,"provider":"claude","permissionMode":"acceptEdits","model":"sonnet","effort":"xhigh","extraArgs":["--verbose"]}"#
        )
    );
    assert_eq!(
        stored(&database, &codex.id, "launch_options").as_deref(),
        Some(
            r#"{"version":1,"provider":"codex","sandbox":"workspace-write","approval":"on-request","model":null,"bypassApprovalsAndSandbox":false,"extraArgs":[]}"#
        )
    );
    assert_eq!(
        stored(&database, &failed.id, "failure_message").as_deref(),
        Some(r#"{"kind":"spawnFailed","reason":"no claude"}"#)
    );
    drop(run);

    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();
    assert_eq!(open.len(), 3);
    assert_eq!(open[0].launch_options, claude_options);
    assert_eq!(open[1].launch_options, codex_options);
    assert_eq!(
        status(&open[2]),
        json!({ "state": "failed", "failure": { "kind": "spawnFailed", "reason": "no claude" } })
    );
}

#[test]
fn rows_an_older_app_wrote_load_unchanged() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    drop(run);
    // The Provider module's `LaunchOptionsView` JSON (no `version`), and failures as JSON.
    execute(
        &database,
        r#"INSERT INTO sessions (id, project_id, provider, name, cwd, status, failure_message,
                                tab_order, created_at, last_active_at, launch_options)
           VALUES ('0191d2c4-0000-7000-8000-000000000001', ?1, 'claude', 'Old', '/w', 'failed',
                   '{"kind":"cwdMissing","path":"/gone"}', 0, 1, 1,
                   '{"provider":"claude","permissionMode":"plan","model":"opus","effort":"high","extraArgs":["--verbose"]}'),
                  ('0191d2c4-0000-7000-8000-000000000002', ?1, 'codex', 'Older', '/w', 'failed',
                   '{"kind":"providerNotInstalled","provider":"codex"}', 1, 1, 1,
                   '{"provider":"codex","sandbox":"read-only","approval":"never","model":"o3","bypassApprovalsAndSandbox":true,"extraArgs":[]}')"#,
        &project_id,
    );

    let run = Run::start(&database, 90_000);
    let open = run.open_sessions();

    assert_eq!(open.len(), 2);
    assert_eq!(
        (&open[0].work_worktree, &open[1].work_worktree),
        (&None, &None),
        "no worktree it works in"
    );
    assert_eq!(
        open[0].launch_options,
        LaunchOptionsView::Claude {
            permission_mode: ClaudePermissionModeView::Plan,
            model: Some("opus".to_owned()),
            effort: Some(ClaudeEffortView::High),
            extra_args: vec!["--verbose".to_owned()],
        }
    );
    assert_eq!(
        open[1].launch_options,
        LaunchOptionsView::Codex {
            sandbox: Some(CodexSandboxView::ReadOnly),
            approval: Some(CodexApprovalView::Never),
            model: Some("o3".to_owned()),
            bypass_approvals_and_sandbox: true,
            extra_args: Vec::new(),
        }
    );
    assert_eq!(
        status(&open[0]),
        json!({ "state": "failed", "failure": { "kind": "cwdMissing", "path": "/gone" } })
    );
    assert_eq!(
        status(&open[1]),
        json!({ "state": "failed", "failure": { "kind": "providerNotInstalled", "provider": "codex" } })
    );
}

#[test]
fn launch_options_of_a_newer_record_version_read_as_the_defaults_with_a_warning() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    drop(run);
    execute(
        &database,
        r#"INSERT INTO sessions (id, project_id, provider, name, cwd, status, tab_order,
                                created_at, last_active_at, launch_options)
           VALUES ('0191d2c4-0000-7000-8000-000000000001', ?, 'claude', 'Newer', '/w',
                   'interrupted', 0, 1, 1,
                   '{"version":2,"provider":"claude","permissionMode":"plan","extraArgs":[]}')"#,
        &project_id,
    );

    let mut open = Vec::new();
    let log = logged(|| open = Run::start(&database, 90_000).open_sessions());

    assert_eq!(
        serde_json::to_value(&open[0].launch_options).expect("json"),
        json!({ "provider": "claude", "permissionMode": "default", "model": null, "effort": null, "extraArgs": [] })
    );
    assert!(
        log.contains("launch options version 2 is newer than this app's (1)"),
        "{log}"
    );
}

/// The Project module's roots, each with a folder whose name is not UTF-8 appended.
struct NonUtf8Roots(OpenProjectRoots);

impl ProjectRoots for NonUtf8Roots {
    fn open_project_root(&self, project_id: ProjectId) -> Option<PathBuf> {
        use test_support::unix::OsStrExt;
        self.0
            .open_project_root(project_id)
            .map(|root| root.join(std::ffi::OsStr::from_bytes(b"caf\xe9")))
    }

    fn project(&self, project_id: ProjectId) -> Option<ProjectLocation> {
        self.0.project(project_id)
    }

    fn root_exists(&self, root: &Path) -> bool {
        self.0.root_exists(root)
    }

    fn reopen_project(&self, root: &Path) -> Result<ProjectId, SessionError> {
        self.0.reopen_project(root)
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_session_whose_folder_is_not_utf8_is_refused_at_the_storage_edge() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start_with_roots(&database, 1_000, |projects| {
        Arc::new(NonUtf8Roots(OpenProjectRoots(projects.clone())))
    });
    let project_id = run.open_project(fixture.root.path());

    let refused = run
        .create(&project_id, "Fix login")
        .expect_err("not stored lossily");

    assert!(matches!(refused, SessionError::Storage(_)), "{refused:?}");
    let reported = sessions::SessionCommandError::from(refused);
    assert!(
        reported.message.contains("is not valid UTF-8"),
        "{}",
        reported.message
    );
    assert!(run.open_sessions().is_empty(), "nothing kept in memory");
    assert_eq!(*run.terminals.started.lock().expect("lock"), 0);
    drop(run);
    assert!(Run::start(&database, 90_000).open_sessions().is_empty());
}

/// Counts the writes to `sessions` rows from now on (`session_writes`).
fn count_session_writes(database: &Database) {
    execute_plain(database, "CREATE TABLE session_writes (at INTEGER)");
    execute_plain(
        database,
        "CREATE TRIGGER count_session_writes AFTER UPDATE ON sessions
         BEGIN INSERT INTO session_writes VALUES (1); END",
    );
}

fn session_writes(database: &Database) -> i64 {
    block_on_storage({
        let pool = database.pool().clone();
        async move {
            sqlx::query("SELECT COUNT(*) FROM session_writes")
                .fetch_one(&pool)
                .await
        }
    })
    .expect("count")
    .get(0)
}

#[test]
fn the_output_poll_writes_a_session_only_when_its_status_changes() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "Fix login").expect("created");
    count_session_writes(&database);

    run.printed(100);
    assert_eq!(
        status(&run.open_sessions()[0]),
        json!({ "state": "working" })
    );
    assert_eq!(session_writes(&database), 1, "running → working");

    for bytes in [200, 300, 300] {
        run.clock.advance(Duration::from_secs(1));
        run.printed(bytes);
    }
    assert_eq!(
        session_writes(&database),
        1,
        "still working: nothing written"
    );

    run.clock.advance(Duration::from_secs(3));
    run.printed(300);
    assert_eq!(status(&run.open_sessions()[0]), json!({ "state": "idle" }));
    assert_eq!(session_writes(&database), 2, "working → idle");
    assert_eq!(row(&database, &session.id).0, "idle");
}

#[test]
fn a_status_the_output_poll_could_not_write_is_kept_and_written_by_the_next_poll() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "Fix login").expect("created");
    execute_plain(
        &database,
        "CREATE TRIGGER refuse_session_writes BEFORE UPDATE ON sessions
         BEGIN SELECT RAISE(ABORT, 'disk on fire'); END",
    );

    let log = logged(|| run.printed(100));

    assert_eq!(
        status(&run.open_sessions()[0]),
        json!({ "state": "working" }),
        "the session follows its CLI anyway"
    );
    assert!(log.contains("cannot save the session's activity"), "{log}");
    assert_eq!(row(&database, &session.id).0, "running");

    execute_plain(&database, "DROP TRIGGER refuse_session_writes");
    run.clock.advance(Duration::from_secs(1));
    run.printed(100);

    assert_eq!(row(&database, &session.id).0, "working", "caught up");
}
