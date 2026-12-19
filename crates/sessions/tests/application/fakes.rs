use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use projects::{ProjectId, WorktreeMode, WorktreeName, WorktreeNameTemplate, WorktreeSettings};
use providers::{ProviderKind, ProviderKindView};
use sessions::wiring::{SessionHandlers, SessionPorts};
use sessions::{
    ChangeSessionStatusCommand, CreateSessionCommand, InterruptSessionsCommand, ProjectLocation,
    ProjectRoots, ProjectWorktrees, ProviderSessionDiscovery, ReportSessionActivityCommand,
    ReportedActivity, SessionActivity, SessionError, SessionEvent, SessionId, SessionLaunch,
    SessionOutput, SessionStatus, SessionTerminals, SessionView, TerminalRef,
    TrackSessionOutputCommand, WorktreeKind,
};
use shared::{BroadcastEventBus, Clock, EventBus, EventSubscription, FixedClock, Timestamp};
use test_support::{drain, fixed_clock};

pub const ROOT: &str = "/work/app";

/// Runs while a fake terminal starts, before `start` returns (to race the start).
pub type StartHook = Box<dyn Fn(&SessionLaunch, &TerminalRef) + Send + Sync>;

/// The id of the `n`-th terminal the fake starts (1-based), in the Terminal module's UUID form.
pub fn terminal(n: usize) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

/// Terminals `terminal(1)`, `terminal(2)`… started in order; records starts and stops.
#[derive(Default)]
pub struct FakeTerminals {
    pub started: Mutex<Vec<SessionLaunch>>,
    pub stopped: Mutex<Vec<TerminalRef>>,
    pub fail_next_start: Mutex<Option<SessionError>>,
    pub on_start: Mutex<Option<StartHook>>,
    /// Where each started terminal's output goes, by terminal id.
    pub outputs: Mutex<HashMap<String, Arc<dyn SessionOutput>>>,
    /// Bytes each started terminal printed, by terminal id.
    pub printed: Mutex<HashMap<String, u64>>,
    /// The folder each terminal's process works in now, by terminal id (when it says).
    pub directories: Mutex<HashMap<String, PathBuf>>,
    /// Everything written to the terminals, in order: (terminal id, data).
    pub written: Mutex<Vec<(String, String)>>,
    /// The next write fails with this error.
    pub fail_next_write: Mutex<Option<SessionError>>,
    /// The pid each terminal's process runs as, by terminal id (when it says).
    pub pids: Mutex<HashMap<String, u32>>,
}

impl FakeTerminals {
    pub fn started(&self) -> Vec<SessionLaunch> {
        self.started.lock().expect("lock").clone()
    }

    pub fn written(&self) -> Vec<(String, String)> {
        self.written.lock().expect("lock").clone()
    }

    pub fn stopped(&self) -> Vec<TerminalRef> {
        self.stopped.lock().expect("lock").clone()
    }

    /// Terminal `terminal` (e.g. `terminal(1)`) prints `bytes` more bytes.
    pub fn print(&self, terminal: &str, bytes: u64) {
        *self
            .printed
            .lock()
            .expect("lock")
            .entry(terminal.to_owned())
            .or_default() += bytes;
    }
}

impl FakeTerminals {
    /// Where terminal `terminal`'s output goes.
    pub fn output_of(&self, terminal: &str) -> Arc<dyn SessionOutput> {
        self.outputs.lock().expect("lock")[terminal].clone()
    }

    /// Terminal `terminal`'s process ended and its output was read to the end.
    pub fn end(&self, terminal: &str) {
        self.outputs.lock().expect("lock").remove(terminal);
    }

    /// Terminal `terminal`'s process runs as `pid`.
    pub fn run_as(&self, terminal: &str, pid: u32) {
        self.pids
            .lock()
            .expect("lock")
            .insert(terminal.to_owned(), pid);
    }

    /// Terminal `terminal`'s process works in `dir` now.
    pub fn move_to(&self, terminal: &str, dir: &str) {
        self.directories
            .lock()
            .expect("lock")
            .insert(terminal.to_owned(), PathBuf::from(dir));
    }
}

impl SessionTerminals for FakeTerminals {
    fn start(
        &self,
        launch: &SessionLaunch,
        output: Arc<dyn SessionOutput>,
    ) -> Result<TerminalRef, SessionError> {
        let planned = self.fail_next_start.lock().expect("lock").take();
        if let Some(error) = planned {
            return Err(error);
        }
        let terminal = {
            let mut started = self.started.lock().expect("lock");
            started.push(launch.clone());
            TerminalRef::new(terminal(started.len()))
        };
        self.printed
            .lock()
            .expect("lock")
            .insert(terminal.as_str().to_owned(), 0);
        self.outputs
            .lock()
            .expect("lock")
            .insert(terminal.as_str().to_owned(), output);
        if let Some(hook) = self.on_start.lock().expect("lock").as_ref() {
            hook(launch, &terminal);
        }
        Ok(terminal)
    }

    fn write(&self, terminal: &TerminalRef, data: &str) -> Result<(), SessionError> {
        let planned = self.fail_next_write.lock().expect("lock").take();
        if let Some(error) = planned {
            return Err(error);
        }
        self.written
            .lock()
            .expect("lock")
            .push((terminal.as_str().to_owned(), data.to_owned()));
        Ok(())
    }

    fn stop(&self, terminal: &TerminalRef) -> Result<(), SessionError> {
        self.stopped.lock().expect("lock").push(terminal.clone());
        Ok(())
    }

    fn output_bytes(&self, terminal: &TerminalRef) -> Option<u64> {
        self.printed
            .lock()
            .expect("lock")
            .get(terminal.as_str())
            .copied()
    }

    fn current_directory(&self, terminal: &TerminalRef) -> Option<PathBuf> {
        self.directories
            .lock()
            .expect("lock")
            .get(terminal.as_str())
            .cloned()
    }

    fn process_id(&self, terminal: &TerminalRef) -> Option<u32> {
        self.pids
            .lock()
            .expect("lock")
            .get(terminal.as_str())
            .copied()
    }
}

/// Projects' worktrees and worktree settings made of what it was told; creating one records it
/// and lists it, unless its name is taken.
#[derive(Default)]
pub struct FakeProjectWorktrees {
    worktrees: Mutex<HashMap<ProjectId, Vec<PathBuf>>>,
    settings: Mutex<HashMap<ProjectId, WorktreeSettings>>,
    taken: Mutex<HashSet<String>>,
    outside_git: Mutex<HashSet<ProjectId>>,
    pub created: Mutex<Vec<(ProjectId, String)>>,
    /// How many `create` calls must have arrived before any of them goes on (0: none waits).
    hold_until: Mutex<usize>,
    arrived: Mutex<usize>,
    all_arrived: Condvar,
}

impl FakeProjectWorktrees {
    /// `project`'s worktrees are `folders` (its root included).
    pub fn list(&self, project: ProjectId, folders: &[&str]) {
        self.worktrees
            .lock()
            .expect("lock")
            .insert(project, folders.iter().map(PathBuf::from).collect());
    }

    pub fn set_mode(&self, project: ProjectId, mode: WorktreeMode, template: &str) {
        self.settings.lock().expect("lock").insert(
            project,
            WorktreeSettings {
                mode,
                name_template: WorktreeNameTemplate::new(template).expect("valid template"),
            },
        );
    }

    /// `project`'s folder is not in a git repository (any more).
    pub fn outside_git(&self, project: ProjectId) {
        self.outside_git.lock().expect("lock").insert(project);
    }

    /// A worktree folder or branch `name` exists already.
    pub fn take(&self, name: &str) {
        self.taken.lock().expect("lock").insert(name.to_owned());
    }

    pub fn created(&self) -> Vec<(ProjectId, String)> {
        self.created.lock().expect("lock").clone()
    }

    /// The first `calls` creations wait for each other (to race concurrent creates; bounded).
    pub fn hold_creates_until(&self, calls: usize) {
        *self.hold_until.lock().expect("lock") = calls;
    }

    fn wait_for_the_others(&self) {
        let wanted = *self.hold_until.lock().expect("lock");
        let mut arrived = self.arrived.lock().expect("lock");
        *arrived += 1;
        self.all_arrived.notify_all();
        while *arrived < wanted {
            let (next, timeout) = self
                .all_arrived
                .wait_timeout(arrived, Duration::from_secs(2))
                .expect("lock");
            arrived = next;
            if timeout.timed_out() {
                break;
            }
        }
    }
}

impl ProjectWorktrees for FakeProjectWorktrees {
    /// The Project module's rule, simplified: the last path in a worktree, the longest
    /// worktree prefix of it (paths compared as written).
    fn worktree_containing(&self, project_id: ProjectId, paths: &[PathBuf]) -> Option<PathBuf> {
        let worktrees = self
            .worktrees
            .lock()
            .expect("lock")
            .get(&project_id)
            .cloned()
            .unwrap_or_default();
        paths.iter().rev().find_map(|path| {
            worktrees
                .iter()
                .filter(|worktree| path.starts_with(worktree))
                .max_by_key(|worktree| worktree.components().count())
                .cloned()
        })
    }

    /// The first listed is the main one (git lists it first).
    fn kind_of(&self, project_id: ProjectId, worktree: &Path) -> WorktreeKind {
        let main = self
            .worktrees
            .lock()
            .expect("lock")
            .get(&project_id)
            .and_then(|listed| listed.first().cloned());
        if main.as_deref() == Some(worktree) {
            WorktreeKind::Main
        } else {
            WorktreeKind::Linked
        }
    }

    fn settings(&self, project_id: ProjectId) -> Option<WorktreeSettings> {
        Some(
            self.settings
                .lock()
                .expect("lock")
                .get(&project_id)
                .cloned()
                .unwrap_or_default(),
        )
    }

    fn create(
        &self,
        project_id: ProjectId,
        name: &WorktreeName,
    ) -> Result<Option<PathBuf>, SessionError> {
        self.wait_for_the_others();
        if self.outside_git.lock().expect("lock").contains(&project_id) {
            return Ok(None);
        }
        if !self.taken.lock().expect("lock").insert(name.to_string()) {
            return Err(SessionError::WorktreeNameTaken(name.to_string()));
        }
        self.created
            .lock()
            .expect("lock")
            .push((project_id, name.to_string()));
        // Component by component, as the Project module joins it (native separators).
        let folder = PathBuf::from(ROOT)
            .join(".claude")
            .join("worktrees")
            .join(name.as_str());
        self.worktrees
            .lock()
            .expect("lock")
            .entry(project_id)
            .or_default()
            .push(folder.clone());
        Ok(Some(folder))
    }
}

/// Known projects (root, open or not), folders that are gone, and the reopens asked for.
#[derive(Default)]
pub struct FakeProjectRoots {
    roots: Mutex<HashMap<ProjectId, (PathBuf, bool)>>,
    missing: Mutex<HashSet<PathBuf>>,
    pub reopened: Mutex<Vec<PathBuf>>,
}

impl FakeProjectRoots {
    pub fn open(&self, root: &str) -> ProjectId {
        let id = ProjectId::new();
        self.roots
            .lock()
            .expect("lock")
            .insert(id, (PathBuf::from(root), true));
        id
    }

    /// Closed (still known); reopening its root opens it again with the same id.
    pub fn close(&self, project_id: ProjectId) {
        if let Some((_, open)) = self.roots.lock().expect("lock").get_mut(&project_id) {
            *open = false;
        }
    }

    /// Not known at all (as if its row were gone).
    pub fn forget(&self, project_id: ProjectId) {
        self.roots.lock().expect("lock").remove(&project_id);
    }

    /// Its folder is gone.
    pub fn remove_folder(&self, root: &str) {
        self.missing
            .lock()
            .expect("lock")
            .insert(PathBuf::from(root));
    }

    pub fn is_open(&self, project_id: ProjectId) -> bool {
        self.open_project_root(project_id).is_some()
    }
}

impl ProjectRoots for FakeProjectRoots {
    fn open_project_root(&self, project_id: ProjectId) -> Option<PathBuf> {
        self.roots
            .lock()
            .expect("lock")
            .get(&project_id)
            .filter(|(_, open)| *open)
            .map(|(root, _)| root.clone())
    }

    fn project(&self, project_id: ProjectId) -> Option<ProjectLocation> {
        self.roots
            .lock()
            .expect("lock")
            .get(&project_id)
            .map(|(root, open)| ProjectLocation {
                name: root
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                root: root.clone(),
                is_open: *open,
            })
    }

    fn root_exists(&self, root: &Path) -> bool {
        !self.missing.lock().expect("lock").contains(root)
    }

    fn reopen_project(&self, root: &Path) -> Result<ProjectId, SessionError> {
        self.reopened.lock().expect("lock").push(root.to_owned());
        let mut roots = self.roots.lock().expect("lock");
        let found =
            roots
                .iter_mut()
                .find(|(_, (known, _))| known == root)
                .map(|(id, (_, open))| {
                    *open = true;
                    *id
                });
        match found {
            Some(id) => Ok(id),
            None => {
                let id = ProjectId::new();
                roots.insert(id, (root.to_owned(), true));
                Ok(id)
            }
        }
    }
}

/// One wait for a CLI session id: provider, cwd, launch time, excluded ids.
pub type DiscoveryWait = (ProviderKind, PathBuf, Timestamp, Vec<String>);

/// Discovered CLI session ids, handed out once each in order; records each wait.
#[derive(Default)]
pub struct FakeDiscovery {
    pub found: Mutex<Vec<String>>,
    pub waits: Mutex<Vec<DiscoveryWait>>,
}

impl FakeDiscovery {
    /// The next waits find these ids, in order (skipping excluded ones).
    pub fn will_find(&self, ids: &[&str]) {
        self.found
            .lock()
            .expect("lock")
            .extend(ids.iter().map(|id| (*id).to_owned()));
    }

    pub fn waits(&self) -> Vec<DiscoveryWait> {
        self.waits.lock().expect("lock").clone()
    }
}

impl ProviderSessionDiscovery for FakeDiscovery {
    fn wait_for(
        &self,
        provider: ProviderKind,
        cwd: &Path,
        started_after: Timestamp,
        exclude: &[String],
    ) -> Option<String> {
        self.waits.lock().expect("lock").push((
            provider,
            cwd.to_owned(),
            started_after,
            exclude.to_vec(),
        ));
        let mut found = self.found.lock().expect("lock");
        let position = found.iter().position(|id| !exclude.contains(id))?;
        Some(found.remove(position))
    }
}

#[derive(Default)]
pub struct RecordingOutput;

impl SessionOutput for RecordingOutput {
    fn send(&self, _chunk: Vec<u8>) {}
}

pub fn output() -> Arc<RecordingOutput> {
    Arc::new(RecordingOutput)
}

pub struct Fixture {
    pub clock: Arc<FixedClock>,
    pub terminals: Arc<FakeTerminals>,
    pub projects: Arc<FakeProjectRoots>,
    pub discovery: Arc<FakeDiscovery>,
    pub worktrees: Arc<FakeProjectWorktrees>,
    pub handlers: Arc<SessionHandlers>,
    pub events: EventSubscription<SessionEvent>,
    /// An open project rooted at `ROOT`.
    pub project: ProjectId,
}

pub fn fixture() -> Fixture {
    fixture_with(|ports| ports)
}

/// `fixture()` with the ports `ports` changes (e.g. another `BranchLookup`).
pub fn fixture_with(ports: impl FnOnce(SessionPorts) -> SessionPorts) -> Fixture {
    let terminals = Arc::new(FakeTerminals::default());
    let projects = Arc::new(FakeProjectRoots::default());
    let discovery = Arc::new(FakeDiscovery::default());
    let project = projects.open(ROOT);
    let clock = fixed_clock(1_000);
    let bus = Arc::new(BroadcastEventBus::<SessionEvent>::default());
    let events = bus.subscribe();
    let worktrees = Arc::new(FakeProjectWorktrees::default());
    let handlers = Arc::new(SessionHandlers::build(ports(SessionPorts {
        worktrees: worktrees.clone(),
        ..SessionPorts::in_memory(
            projects.clone(),
            terminals.clone(),
            discovery.clone(),
            clock.clone(),
            bus,
        )
    })));
    Fixture {
        clock,
        terminals,
        projects,
        discovery,
        worktrees,
        handlers,
        events,
        project,
    }
}

pub fn create_command(
    project: ProjectId,
    provider: ProviderKindView,
    name: Option<&str>,
) -> CreateSessionCommand {
    CreateSessionCommand {
        project_id: project.to_string(),
        provider,
        name: name.map(str::to_owned),
        worktree: None,
        cols: 80,
        rows: 24,
        launch_options: None,
    }
}

impl Fixture {
    /// A Claude session in the fixture's project, already running.
    pub fn create(&self, name: Option<&str>) -> SessionView {
        self.handlers
            .create_session
            .handle(
                create_command(self.project, ProviderKindView::Claude, name),
                output(),
            )
            .expect("created")
    }

    /// A Codex session in the fixture's project, already running.
    pub fn create_codex(&self, name: Option<&str>) -> SessionView {
        self.handlers
            .create_session
            .handle(
                create_command(self.project, ProviderKindView::Codex, name),
                output(),
            )
            .expect("created")
    }

    /// The open session `id` as the UI sees it now.
    pub fn view(&self, id: &str) -> SessionView {
        self.handlers
            .list_open_sessions
            .handle(sessions::ListOpenSessionsQuery {})
            .into_iter()
            .find(|session| session.id == id)
            .expect("open session")
    }

    /// `session`'s CLI reports `activity` now (as the app received it).
    pub fn report(&self, session: &SessionView, activity: SessionActivity) {
        self.handlers
            .report_session_activity
            .handle(ReportSessionActivityCommand {
                report: ReportedActivity {
                    session_id: SessionId::parse(&session.id).expect("session id"),
                    provider_session_id: session.provider_session_id.clone(),
                    cwd: None,
                    at: self.clock.now(),
                    fired: None,
                    tool: None,
                    activity,
                },
            })
            .expect("reported");
    }

    /// The output-activity job ticks now.
    pub fn track_output(&self) {
        self.handlers
            .track_session_output
            .handle(TrackSessionOutputCommand {});
    }

    /// Moves the clock `seconds` forward.
    pub fn advance(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }

    /// Terminal `terminal` (e.g. `terminal(1)`) of `session` exited with `code`.
    pub fn exit(&self, session: &SessionView, terminal: &str, code: u32) {
        self.handlers
            .change_session_status
            .handle(ChangeSessionStatusCommand {
                session_id: SessionId::parse(&session.id).expect("uuid"),
                status: SessionStatus::Exited { code },
                terminal_id: Some(terminal.to_owned()),
            })
            .expect("status reported");
    }

    /// A session of `provider` in the fixture's project, already running.
    pub fn create_of(&self, provider: ProviderKindView, name: Option<&str>) -> SessionView {
        self.handlers
            .create_session
            .handle(create_command(self.project, provider, name), output())
            .expect("created")
    }

    /// The app quits: live sessions are interrupted (and await restore, as on the next start).
    pub fn quit(&self) -> usize {
        self.handlers
            .interrupt_sessions
            .handle(InterruptSessionsCommand)
    }

    pub fn open_ids(&self) -> Vec<String> {
        self.handlers
            .list_open_sessions
            .handle(sessions::ListOpenSessionsQuery {})
            .into_iter()
            .map(|session| session.id)
            .collect()
    }

    /// Every event already published.
    pub fn drain(&mut self) -> Vec<SessionEvent> {
        drain(&mut self.events)
    }
}

pub fn status_json(session: &SessionView) -> serde_json::Value {
    serde_json::to_value(&session.status).expect("json")
}

impl FakeTerminals {
    /// The ids of the stopped terminals, in order.
    pub fn stopped_ids(&self) -> Vec<String> {
        self.stopped()
            .iter()
            .map(|terminal| terminal.as_str().to_owned())
            .collect()
    }
}
