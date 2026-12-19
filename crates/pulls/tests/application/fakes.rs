use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::Duration;

use changes::wiring::{FakeGit, FakeGitStateWatcher};
use pulls::wiring::{PullHandlers, PullPorts};
use pulls::{
    BranchKey, CheckState, CodeHost, HostAnswer, Mergeable, PullRequestChanged, PullRequestCheck,
    PullRequestState, PullRequestStatus, ReviewDecision, WorkLocation, WorkLocations,
};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock, MutexExt, Timestamp};
use test_support::{TIMEOUT, abs, eventually};

pub static MAIN: LazyLock<String> = LazyLock::new(|| abs("/work/app"));
pub static LOGIN: LazyLock<String> = LazyLock::new(|| abs("/work/app/.claude/worktrees/login"));
/// A folder inside `LOGIN`.
pub static LOGIN_SRC: LazyLock<String> =
    LazyLock::new(|| abs("/work/app/.claude/worktrees/login/src"));

pub fn path(text: &str) -> PathBuf {
    PathBuf::from(text)
}

/// Whether this process's thread named `name` is blocked (on a lock, a condition, a join), as
/// Linux reports it in `/proc`; `false` while it runs or before it exists.
pub fn thread_is_blocked(name: &str) -> bool {
    let Ok(threads) = fs::read_dir("/proc/self/task") else {
        return false;
    };
    threads.flatten().any(|thread| {
        let dir = thread.path();
        let named = fs::read_to_string(dir.join("comm")).is_ok_and(|comm| comm.trim_end() == name);
        // `tid (comm) state …`: the state follows the last `)`.
        let blocked = fs::read_to_string(dir.join("stat")).is_ok_and(|stat| {
            stat.rsplit_once(')')
                .and_then(|(_, rest)| rest.split_whitespace().next())
                == Some("S")
        });
        named && blocked
    })
}

/// Whether this process has a thread named `name` (Linux's `/proc`).
pub fn thread_exists(name: &str) -> bool {
    let Ok(threads) = fs::read_dir("/proc/self/task") else {
        return false;
    };
    threads.flatten().any(|thread| {
        fs::read_to_string(thread.path().join("comm")).is_ok_and(|comm| comm.trim_end() == name)
    })
}

/// Where work happens: what the test says.
#[derive(Default)]
pub struct FakeLocations {
    locations: Mutex<Vec<WorkLocation>>,
}

impl FakeLocations {
    /// Someone works in each of `folders`.
    pub fn set(&self, folders: &[&str]) {
        self.set_ended(folders, &[]);
    }

    /// Someone works in each of `active`; whoever worked in each of `ended` ended.
    pub fn set_ended(&self, active: &[&str], ended: &[&str]) {
        *self.locations.lock_unpoisoned() = active
            .iter()
            .map(|folder| WorkLocation::active(*folder))
            .chain(ended.iter().map(|folder| WorkLocation::finished(*folder)))
            .collect();
    }
}

impl WorkLocations for FakeLocations {
    fn locations(&self) -> Vec<WorkLocation> {
        self.locations.lock_unpoisoned().clone()
    }
}

/// A host that answers what it was told per branch (no pull request by default), counts its
/// calls and can hold them until the test opens its gate.
#[derive(Default)]
pub struct FakeHost {
    answers: Mutex<HashMap<String, HostAnswer>>,
    /// The worktree asked from and the branch asked about.
    calls: Mutex<Vec<(PathBuf, String)>>,
    gate: Mutex<bool>,
    gate_changed: Condvar,
    in_flight: AtomicUsize,
    pub most_in_flight: AtomicUsize,
}

impl FakeHost {
    pub fn answer(&self, branch: &str, answer: HostAnswer) {
        self.answers
            .lock_unpoisoned()
            .insert(branch.to_owned(), answer);
    }

    /// The branches asked about, in order.
    pub fn calls(&self) -> Vec<String> {
        self.calls
            .lock_unpoisoned()
            .iter()
            .map(|(_, branch)| branch.clone())
            .collect()
    }

    /// The worktrees asked from, in order.
    pub fn asked_from(&self) -> Vec<PathBuf> {
        self.calls
            .lock_unpoisoned()
            .iter()
            .map(|(worktree, _)| worktree.clone())
            .collect()
    }

    /// From now on calls wait until `open`.
    pub fn hold(&self) {
        *self.gate.lock_unpoisoned() = true;
    }

    pub fn open(&self) {
        *self.gate.lock_unpoisoned() = false;
        self.gate_changed.notify_all();
    }

    pub fn in_flight(&self) -> usize {
        self.in_flight.load(Ordering::SeqCst)
    }

    /// Waits (bounded) until `count` calls are held at the gate.
    pub fn wait_for_in_flight(&self, count: usize) {
        assert!(
            eventually(TIMEOUT, || self.in_flight() >= count),
            "only {} in flight",
            self.in_flight()
        );
    }
}

impl CodeHost for FakeHost {
    fn pull_request(&self, worktree: &Path, key: &BranchKey) -> HostAnswer {
        self.calls
            .lock_unpoisoned()
            .push((worktree.to_path_buf(), key.branch().to_owned()));
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_in_flight.fetch_max(now, Ordering::SeqCst);
        let mut held = self.gate.lock_unpoisoned();
        while *held {
            held = self
                .gate_changed
                .wait(held)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        drop(held);
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        self.answers
            .lock_unpoisoned()
            .get(key.branch())
            .cloned()
            .unwrap_or(HostAnswer::NoPullRequest)
    }
}

/// The module on fakes, with its clock and its event bus.
pub struct Module {
    pub handlers: PullHandlers,
    pub git: Arc<FakeGit>,
    pub watcher: Arc<FakeGitStateWatcher>,
    pub locations: Arc<FakeLocations>,
    pub host: Arc<FakeHost>,
    pub clock: Arc<FixedClock>,
    pub changed: Arc<BroadcastEventBus<PullRequestChanged>>,
}

pub const START: Timestamp = Timestamp::from_millis(1_800_000_000_000);

impl Module {
    pub fn new() -> Self {
        let git = Arc::new(FakeGit::default());
        let watcher = Arc::new(FakeGitStateWatcher::default());
        let locations = Arc::new(FakeLocations::default());
        let host = Arc::new(FakeHost::default());
        let clock = Arc::new(FixedClock::new(START));
        let changed = Arc::new(BroadcastEventBus::<PullRequestChanged>::default());
        let handlers = PullHandlers::build(PullPorts {
            host: host.clone(),
            git: git.clone(),
            watcher: watcher.clone(),
            locations: locations.clone(),
            clock: clock.clone(),
            changed: changed.clone(),
        });
        Self {
            handlers,
            git,
            watcher,
            locations,
            host,
            clock,
            changed,
        }
    }

    pub fn subscribe(&self) -> EventSubscription<PullRequestChanged> {
        self.changed.subscribe()
    }

    pub fn advance(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

pub fn check(name: &str, state: CheckState) -> PullRequestCheck {
    PullRequestCheck {
        name: name.to_owned(),
        state,
        conclusion: None,
        url: Some(format!("https://github.com/acme/app/actions/runs/1/{name}")),
        started_at: Some("2026-12-14T10:00:00Z".to_owned()),
        completed_at: None,
    }
}

/// An open pull request #`number` of `branch` with `checks`.
pub fn pull_request(number: u32, branch: &str, checks: Vec<PullRequestCheck>) -> HostAnswer {
    HostAnswer::PullRequest(Box::new(PullRequestStatus {
        number,
        title: format!("Work on {branch}"),
        url: format!("https://github.com/acme/app/pull/{number}"),
        state: PullRequestState::Open,
        is_draft: false,
        head_branch: branch.to_owned(),
        base_branch: "main".to_owned(),
        head_commit: Some("c0ffee".to_owned()),
        checks,
        review_decision: Some(ReviewDecision::ReviewRequired),
        unresolved_threads: Some(2),
        mergeable: Mergeable::Mergeable,
        updated_at: Some("2026-12-14T10:05:00Z".to_owned()),
    }))
}
