//! In-memory fakes of the Runs module's ports, and a fixture wiring them.

use std::collections::{BTreeSet, HashMap};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

use agents::AgentId;
use projects::ProjectId;
use runs::wiring::{RunEvents, RunHandlers, RunPorts, in_memory_run_configurations};
use runs::{
    AnnotationTarget, FolderListing, MessageDelivery, PickMode, PortProbe, PreviewEvent,
    PreviewFiles, PreviewHost, PreviewId, PreviewNavigation, PreviewRect, PreviewSpec, RunError,
    RunLaunch, RunOutput, RunSourceFiles, RunTerminals, RunsChanged, SessionPrompt, SnapshotArea,
    SubagentDirectory, TerminalRef,
};
use sessions::SessionId;
use shared::{BroadcastEventBus, EventBus, EventSubscription, FailureCause, FixedClock};
use test_support::fixed_clock;

/// The worktree the tests run in (`/work/app`, this system's spelling).
pub fn worktree() -> String {
    test_support::abs("/work/app")
}

/// The id of the `n`th terminal the fake spawned (1-based): a valid terminal id.
pub fn t(n: usize) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Default)]
pub struct FakeTerminals {
    pub spawned: Mutex<Vec<(TerminalRef, RunLaunch)>>,
    pub outputs: Mutex<HashMap<String, Arc<dyn RunOutput>>>,
    pub killed: Mutex<Vec<TerminalRef>>,
    pub fail: Mutex<Option<String>>,
    /// Every kill fails (after being recorded): the process is gone already.
    pub fail_kill: Mutex<bool>,
}

impl FakeTerminals {
    /// The process of terminal `id` prints `text`.
    pub fn print(&self, id: &str, text: &str) {
        let output = lock(&self.outputs)
            .get(id)
            .cloned()
            .expect("a spawned terminal");
        output.send(text.as_bytes().to_vec());
    }

    pub fn launches(&self) -> Vec<RunLaunch> {
        lock(&self.spawned)
            .iter()
            .map(|(_, launch)| launch.clone())
            .collect()
    }

    pub fn killed(&self) -> Vec<String> {
        lock(&self.killed).iter().map(ToString::to_string).collect()
    }
}

impl RunTerminals for FakeTerminals {
    fn spawn(
        &self,
        launch: &RunLaunch,
        output: Arc<dyn RunOutput>,
    ) -> Result<TerminalRef, RunError> {
        let planned = lock(&self.fail).clone();
        if let Some(reason) = planned {
            return Err(RunError::Terminal(FailureCause::boxed(reason.into())));
        }
        let mut spawned = lock(&self.spawned);
        let terminal = TerminalRef::new(t(spawned.len() + 1));
        spawned.push((terminal.clone(), launch.clone()));
        lock(&self.outputs).insert(terminal.to_string(), output);
        Ok(terminal)
    }

    fn kill(&self, terminal: &TerminalRef) -> Result<(), RunError> {
        lock(&self.killed).push(terminal.clone());
        if *lock(&self.fail_kill) {
            return Err(RunError::Terminal(FailureCause::boxed(
                "no such process".into(),
            )));
        }
        Ok(())
    }
}

/// The port the fake system gives when asked for any free one (unless it is taken).
pub const ANY_FREE_PORT: u16 = 45_000;

#[derive(Default)]
pub struct FakeProbe {
    pub taken: Mutex<BTreeSet<u16>>,
    /// Every port asked about, in order.
    pub asked: Mutex<Vec<u16>>,
    /// A taken port and the ask that finds it free (the old process lets it go).
    pub freed_on_ask: Mutex<Option<(u16, usize)>>,
}

impl FakeProbe {
    /// How many times `port` was asked about.
    pub fn times_asked(&self, port: u16) -> usize {
        lock(&self.asked)
            .iter()
            .filter(|&&asked| asked == port)
            .count()
    }

    pub fn take(&self, port: u16) {
        lock(&self.taken).insert(port);
    }

    pub fn free(&self, port: u16) {
        lock(&self.taken).remove(&port);
    }

    /// `port` is taken until it is asked about for the `ask`-th time (counting from 1).
    pub fn free_on_ask(&self, port: u16, ask: usize) {
        self.take(port);
        *lock(&self.freed_on_ask) = Some((port, ask));
    }
}

impl PortProbe for FakeProbe {
    fn is_free(&self, port: u16) -> bool {
        lock(&self.asked).push(port);
        if *lock(&self.freed_on_ask) == Some((port, self.times_asked(port))) {
            self.free(port);
        }
        !lock(&self.taken).contains(&port)
    }

    fn any_free(&self) -> Option<u16> {
        Some(ANY_FREE_PORT).filter(|port| self.is_free(*port))
    }
}

/// Files by absolute path; folders are their paths' parents.
#[derive(Default)]
pub struct FakeSources {
    pub files: Mutex<HashMap<PathBuf, String>>,
    /// Every path read that is there, in order.
    pub reads: Mutex<Vec<PathBuf>>,
    /// Links to folders: what each one really is.
    pub links: Mutex<HashMap<PathBuf, PathBuf>>,
    /// Reading waits here, when a test asks so.
    pub gate: Mutex<Option<Arc<Barrier>>>,
}

impl FakeSources {
    pub fn put(&self, relative: &str, text: &str) {
        self.put_in(&worktree(), relative, text);
    }

    pub fn put_in(&self, worktree: &str, relative: &str, text: &str) {
        lock(&self.files).insert(Path::new(worktree).join(relative), text.to_owned());
    }

    /// The folder `link` of the worktree is a link to its folder `target`.
    pub fn link(&self, link: &str, target: &str) {
        let at = |relative: &str| Path::new(&worktree()).join(relative);
        lock(&self.links).insert(at(link), at(target));
    }

    /// How many times `relative` was read in the worktree.
    pub fn times_read(&self, relative: &str) -> usize {
        let path = Path::new(&worktree()).join(relative);
        lock(&self.reads)
            .iter()
            .filter(|read| **read == path)
            .count()
    }

    /// `path` of `worktree`, with its links resolved.
    fn real(&self, worktree: &Path, path: &str) -> PathBuf {
        let path = worktree.join(path);
        lock(&self.links)
            .iter()
            .find_map(|(link, target)| Some(target.join(path.strip_prefix(link).ok()?)))
            .unwrap_or(path)
    }

    fn children(&self, dir: &Path, folders: bool) -> FolderListing {
        let mut names = BTreeSet::new();
        for path in lock(&self.files).keys() {
            let Ok(rest) = path.strip_prefix(dir) else {
                continue;
            };
            let parts: Vec<_> = rest.components().collect();
            if (folders && parts.len() > 1) || (!folders && parts.len() == 1) {
                names.insert(parts[0].as_os_str().to_string_lossy().into_owned());
            }
        }
        FolderListing {
            entries: names.len(),
            names: names.into_iter().collect(),
        }
    }
}

impl RunSourceFiles for FakeSources {
    fn read(&self, worktree: &Path, path: &str) -> Option<String> {
        let gate = lock(&self.gate).take();
        if let Some(gate) = gate {
            // Once to say the scan is here, once to let it go on.
            gate.wait();
            gate.wait();
        }
        let path = self.real(worktree, path);
        let text = lock(&self.files).get(&path).cloned()?;
        lock(&self.reads).push(path);
        Some(text)
    }

    fn exists(&self, worktree: &Path, path: &str) -> bool {
        lock(&self.files).contains_key(&self.real(worktree, path))
    }

    fn folder(&self, worktree: &Path, dir: &str) -> Option<PathBuf> {
        let folder = self.real(worktree, dir);
        lock(&self.files)
            .keys()
            .any(|file| file.starts_with(&folder))
            .then_some(folder)
    }

    fn subdirs(&self, worktree: &Path, dir: &str) -> FolderListing {
        self.children(&self.real(worktree, dir), true)
    }

    fn files(&self, worktree: &Path, dir: &str) -> FolderListing {
        self.children(&self.real(worktree, dir), false)
    }
}

#[derive(Default)]
pub struct FakePrompt {
    pub typed: Mutex<Vec<(SessionId, String)>>,
    pub refuse: Mutex<Option<String>>,
    /// Writing to the session's terminal fails with this I/O error.
    pub fail: Mutex<Option<io::ErrorKind>>,
}

impl FakePrompt {
    /// Typing into the session fails with an I/O error of `kind`.
    pub fn fail_with(&self, kind: io::ErrorKind) {
        *lock(&self.fail) = Some(kind);
    }
}

impl SessionPrompt for FakePrompt {
    fn type_into(&self, session_id: SessionId, text: &str) -> Result<MessageDelivery, RunError> {
        let planned = lock(&self.refuse).clone();
        if let Some(reason) = planned {
            return Err(RunError::SessionUnavailable(FailureCause::boxed(
                reason.into(),
            )));
        }
        let failing = *lock(&self.fail);
        if let Some(kind) = failing {
            return Err(RunError::SendFailed(FailureCause::new(io::Error::from(
                kind,
            ))));
        }
        lock(&self.typed).push((session_id, text.to_owned()));
        Ok(MessageDelivery::Delivered)
    }
}

pub struct FakeSubagents;

impl SubagentDirectory for FakeSubagents {
    fn target(
        &self,
        _session_id: SessionId,
        agent_id: &AgentId,
        worktree: Option<PathBuf>,
    ) -> AnnotationTarget {
        AnnotationTarget::Subagent {
            agent_id: agent_id.clone(),
            agent_type: Some("ui-feature-builder".to_owned()),
            description: Some("Build the run panel".to_owned()),
            worktree,
        }
    }
}

#[derive(Default)]
pub struct FakeHost {
    pub calls: Mutex<Vec<String>>,
    pub opened: Mutex<Vec<PreviewSpec>>,
    /// A host that takes no snapshots (macOS's for now).
    pub without_snapshots: std::sync::atomic::AtomicBool,
}

impl FakeHost {
    pub fn calls(&self) -> Vec<String> {
        lock(&self.calls).clone()
    }

    fn record(&self, call: String) {
        lock(&self.calls).push(call);
    }
}

impl PreviewHost for FakeHost {
    fn open(&self, spec: &PreviewSpec) -> Result<(), RunError> {
        lock(&self.opened).push(spec.clone());
        self.record(format!("open {} {}", spec.url, spec.visible));
        Ok(())
    }

    fn close(&self, _id: PreviewId) -> Result<(), RunError> {
        self.record("close".to_owned());
        Ok(())
    }

    fn set_bounds(&self, _id: PreviewId, bounds: PreviewRect) -> Result<(), RunError> {
        self.record(format!("bounds {}x{}", bounds.width(), bounds.height()));
        Ok(())
    }

    fn set_visible(&self, _id: PreviewId, visible: bool) -> Result<(), RunError> {
        self.record(format!("visible {visible}"));
        Ok(())
    }

    fn navigate(&self, _id: PreviewId, navigation: &PreviewNavigation) -> Result<(), RunError> {
        self.record(match navigation {
            PreviewNavigation::To(url) => format!("navigate {url}"),
            PreviewNavigation::Back => "back".to_owned(),
            PreviewNavigation::Forward => "forward".to_owned(),
            PreviewNavigation::Reload => "reload".to_owned(),
        });
        Ok(())
    }

    fn start_picking(&self, _id: PreviewId, mode: PickMode) -> Result<(), RunError> {
        self.record(format!("pick {mode:?}"));
        Ok(())
    }

    fn stop_picking(&self, _id: PreviewId) -> Result<(), RunError> {
        self.record("stop picking".to_owned());
        Ok(())
    }

    fn takes_snapshots(&self) -> bool {
        !self
            .without_snapshots
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    fn snapshot(&self, _id: PreviewId, area: SnapshotArea) -> Result<Vec<u8>, RunError> {
        self.record(match area {
            SnapshotArea::Visible => "snapshot visible".to_owned(),
            SnapshotArea::FullPage => "snapshot page".to_owned(),
            SnapshotArea::Region(rect) => format!(
                "snapshot {},{} {}x{}",
                rect.x(),
                rect.y(),
                rect.width(),
                rect.height()
            ),
        });
        Ok(b"\x89PNG".to_vec())
    }
}

#[derive(Default)]
pub struct FakePreviewFiles {
    pub saved: Mutex<Vec<PathBuf>>,
    /// Saving a snapshot fails with this I/O error.
    pub fail: Mutex<Option<io::ErrorKind>>,
}

impl FakePreviewFiles {
    /// Saving a snapshot fails with an I/O error of `kind`.
    pub fn fail_with(&self, kind: io::ErrorKind) {
        *lock(&self.fail) = Some(kind);
    }
}

impl PreviewFiles for FakePreviewFiles {
    fn profile_dir(&self, worktree: Option<&Path>) -> PathBuf {
        // The worktree's folders under the profiles' folder, drive and root left out.
        let name: PathBuf = worktree.map_or_else(
            || PathBuf::from("default"),
            |w| {
                w.components()
                    .filter(|part| matches!(part, Component::Normal(_)))
                    .collect()
            },
        );
        test_support::abs_path("/data/profiles").join(name)
    }

    fn save_snapshot(&self, _png: &[u8]) -> Result<PathBuf, RunError> {
        let failing = *lock(&self.fail);
        if let Some(kind) = failing {
            return Err(RunError::Files(FailureCause::new(io::Error::from(kind))));
        }
        let mut saved = lock(&self.saved);
        let path = test_support::abs_path(&format!("/data/snapshots/{}.png", saved.len() + 1));
        saved.push(path.clone());
        Ok(path)
    }

    fn read_snapshot(&self, path: &Path) -> Result<Vec<u8>, RunError> {
        if self.is_snapshot(path) {
            Ok(b"\x89PNG".to_vec())
        } else {
            Err(RunError::NotASnapshot(path.display().to_string()))
        }
    }

    fn is_snapshot(&self, path: &Path) -> bool {
        lock(&self.saved).iter().any(|saved| saved == path)
    }
}

pub struct Fixture {
    pub handlers: RunHandlers,
    pub terminals: Arc<FakeTerminals>,
    pub probe: Arc<FakeProbe>,
    pub sources: Arc<FakeSources>,
    pub prompt: Arc<FakePrompt>,
    pub host: Arc<FakeHost>,
    pub preview_files: Arc<FakePreviewFiles>,
    pub clock: Arc<FixedClock>,
    pub runs_changed: EventSubscription<RunsChanged>,
    pub preview_events: EventSubscription<PreviewEvent>,
    pub project: ProjectId,
    pub session: SessionId,
}

/// The app's dev server port: previews refuse it.
pub const APP_PORT: u16 = 1420;

pub fn fixture() -> Fixture {
    fixture_with_port_wait(Duration::from_millis(200))
}

/// A fixture whose start and restart wait up to `port_wait` for a run's previous port.
pub fn fixture_with_port_wait(port_wait: Duration) -> Fixture {
    let terminals = Arc::new(FakeTerminals::default());
    let probe = Arc::new(FakeProbe::default());
    let sources = Arc::new(FakeSources::default());
    let prompt = Arc::new(FakePrompt::default());
    let host = Arc::new(FakeHost::default());
    let files = Arc::new(FakePreviewFiles::default());
    let clock = fixed_clock(1_000);
    let runs_changed: Arc<dyn EventBus<RunsChanged>> =
        Arc::new(BroadcastEventBus::<RunsChanged>::default());
    let previews: Arc<dyn EventBus<PreviewEvent>> =
        Arc::new(BroadcastEventBus::<PreviewEvent>::default());
    let events = RunEvents {
        runs_changed: runs_changed.clone(),
        previews: previews.clone(),
    };
    let handlers = RunHandlers::build(RunPorts {
        configurations: in_memory_run_configurations(),
        terminals: terminals.clone(),
        probe: probe.clone(),
        sources: sources.clone(),
        prompt: prompt.clone(),
        subagents: Arc::new(FakeSubagents),
        preview_host: host.clone(),
        preview_files: files.clone(),
        clock: clock.clone(),
        events,
        refused_ports: vec![APP_PORT],
        port_wait,
    });
    Fixture {
        handlers,
        terminals,
        probe,
        sources,
        prompt,
        host,
        preview_files: files,
        clock,
        runs_changed: runs_changed.subscribe(),
        preview_events: previews.subscribe(),
        project: ProjectId::new(),
        session: SessionId::new(),
    }
}
