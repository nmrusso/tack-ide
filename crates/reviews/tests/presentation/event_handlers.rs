use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

use changes::{ChangesUpdated, RefreshReason, RepoPath};
use projects::ProjectId;
use reviews::wiring::{ReviewCommentStore, ReviewHandlers, ReviewPorts};
use reviews::{ReviewCommentStateView, ReviewCommentsChanged, ReviewError, WorktreeFiles};
use sessions::SessionId;
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};
use test_support::{TIMEOUT, eventually};

use crate::fakes::{FakeSessions, FakeSubagents, WORKTREE, comment_on, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn updated_changes_of_a_worktree_re_anchor_its_drafts() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let _subscribers_run_on = runtime.enter();
    let fixture = fixture();
    let updates = BroadcastEventBus::<ChangesUpdated>::default();
    fixture
        .handlers
        .start_event_handlers(&updates)
        .expect("started on the test's runtime");
    fixture.add(comment_on(fixture.session, 1, "a", "x"));
    fixture.files.put(WORKTREE, "src/lib.rs", Some("b\n"));

    updates.publish(ChangesUpdated {
        root: PathBuf::from(WORKTREE),
        repository: PathBuf::from("/work/app/.git"),
        reasons: vec![RefreshReason::WorkingTree],
    });

    assert!(eventually(TIMEOUT, || {
        fixture.list(WORKTREE)[0].state == ReviewCommentStateView::Outdated
    }));
}

/// Files that block each read until the test answers (or 5 s pass), recording on which thread
/// they were read and whether the answer came in time. Every file is gone.
struct HeldFiles {
    answer: Mutex<Receiver<()>>,
    reads: Mutex<Vec<(ThreadId, bool)>>,
}

impl WorktreeFiles for HeldFiles {
    fn current_text(&self, _: &Path, _: &RepoPath) -> Result<Option<String>, ReviewError> {
        let answered = self
            .answer
            .lock()
            .expect("lock")
            .recv_timeout(Duration::from_secs(5))
            .is_ok();
        self.reads
            .lock()
            .expect("lock")
            .push((std::thread::current().id(), answered));
        Ok(None)
    }
}

#[tokio::test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
async fn re_anchoring_runs_off_the_async_workers() {
    let (answer, answered) = mpsc::channel();
    let files = Arc::new(HeldFiles {
        answer: Mutex::new(answered),
        reads: Mutex::new(Vec::new()),
    });
    let sessions = Arc::new(FakeSessions::default());
    let session = SessionId::new();
    sessions
        .projects
        .lock()
        .expect("lock")
        .insert(session, ProjectId::new());
    let handlers = ReviewHandlers::build(ReviewPorts {
        comments: ReviewCommentStore::in_memory(),
        sessions,
        subagents: Arc::new(FakeSubagents::default()),
        files: files.clone(),
        clock: Arc::new(FixedClock::new(Timestamp::from_millis(1_000))),
        events: Arc::new(BroadcastEventBus::<ReviewCommentsChanged>::default()),
    });
    handlers
        .add_review_comment
        .handle(comment_on(session, 1, "a", "x"))
        .expect("added");
    let updates = BroadcastEventBus::<ChangesUpdated>::default();
    handlers
        .start_event_handlers(&updates)
        .expect("started on the test's runtime");
    let worker = std::thread::current().id();

    updates.publish(ChangesUpdated {
        root: PathBuf::from(WORKTREE),
        repository: PathBuf::from("/work/app/.git"),
        reasons: vec![RefreshReason::WorkingTree],
    });
    // The re-anchoring blocks reading until this test (on the only async worker) answers: run
    // on this worker, it would time out instead.
    tokio::time::sleep(Duration::from_millis(20)).await;
    answer.send(()).ok();
    let read = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let first = files.reads.lock().expect("lock").first().copied();
            if let Some(read) = first {
                return read;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the worktree was re-anchored");

    assert!(read.1, "the async worker was blocked by the re-anchoring");
    assert_ne!(read.0, worker);
}
