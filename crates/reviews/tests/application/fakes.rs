use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use agents::AgentId;
use changes::RepoPath;
use projects::ProjectId;
use reviews::wiring::{ReviewCommentStore, ReviewHandlers, ReviewPorts};
use reviews::{
    AddReviewCommentCommand, DiffSideView, ListReviewCommentsQuery, PreviewReviewQuery,
    ReviewCommentView, ReviewCommentsChanged, ReviewError, ReviewSessions, ReviewTarget,
    SendReviewCommand, SubagentDirectory, WorktreeFiles,
};
use sessions::{InputDelivery, SessionId};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock};
use test_support::{abs, drain, fixed_clock};

pub static WORKTREE: LazyLock<String> = LazyLock::new(|| abs("/work/app"));
pub static SUBAGENT_WORKTREE: LazyLock<String> =
    LazyLock::new(|| abs("/work/app/.claude/worktrees/t1"));

/// Sessions of known projects; what is sent to them is recorded and taken as `delivery`, or
/// refused with `refusal` when set.
#[derive(Default)]
pub struct FakeSessions {
    pub projects: Mutex<HashMap<SessionId, ProjectId>>,
    pub sent: Mutex<Vec<(SessionId, String)>>,
    pub delivery: Mutex<Option<InputDelivery>>,
    pub refusal: Mutex<Option<ReviewError>>,
}

impl FakeSessions {
    pub fn sent(&self) -> Vec<(SessionId, String)> {
        self.sent.lock().expect("lock").clone()
    }
}

impl ReviewSessions for FakeSessions {
    fn project_of(&self, session_id: SessionId) -> Option<ProjectId> {
        self.projects
            .lock()
            .expect("lock")
            .get(&session_id)
            .copied()
    }

    fn send(&self, session_id: SessionId, message: &str) -> Result<InputDelivery, ReviewError> {
        let planned = self.refusal.lock().expect("lock").clone();
        if let Some(error) = planned {
            return Err(error);
        }
        self.sent
            .lock()
            .expect("lock")
            .push((session_id, message.to_owned()));
        Ok(self
            .delivery
            .lock()
            .expect("lock")
            .unwrap_or(InputDelivery::Delivered))
    }
}

/// Subagents it was told about: (type, description) by id.
#[derive(Default)]
pub struct FakeSubagents {
    pub known: Mutex<HashMap<String, (String, String)>>,
}

impl SubagentDirectory for FakeSubagents {
    fn target(&self, _session_id: SessionId, agent_id: &AgentId) -> ReviewTarget {
        let known = self
            .known
            .lock()
            .expect("lock")
            .get(agent_id.as_str())
            .cloned();
        ReviewTarget::Subagent {
            agent_id: agent_id.clone(),
            agent_type: known.as_ref().map(|(kind, _)| kind.clone()),
            description: known.map(|(_, description)| description),
        }
    }
}

/// Files by (worktree, path): `Some(text)`, `None` (gone or not text); one not listed cannot be
/// read.
#[derive(Default)]
pub struct FakeFiles {
    pub files: Mutex<HashMap<(PathBuf, String), Option<String>>>,
    pub reads: Mutex<usize>,
}

impl FakeFiles {
    pub fn put(&self, worktree: &str, file: &str, text: Option<&str>) {
        self.files.lock().expect("lock").insert(
            (PathBuf::from(worktree), file.to_owned()),
            text.map(str::to_owned),
        );
    }
}

impl WorktreeFiles for FakeFiles {
    fn current_text(
        &self,
        worktree: &Path,
        file: &RepoPath,
    ) -> Result<Option<String>, ReviewError> {
        *self.reads.lock().expect("lock") += 1;
        self.files
            .lock()
            .expect("lock")
            .get(&(worktree.to_path_buf(), file.as_str().to_owned()))
            .cloned()
            .ok_or_else(|| ReviewError::FileUnreadable(file.to_string()))
    }
}

pub struct Fixture {
    pub handlers: ReviewHandlers,
    pub sessions: Arc<FakeSessions>,
    pub subagents: Arc<FakeSubagents>,
    pub files: Arc<FakeFiles>,
    pub clock: Arc<FixedClock>,
    pub events: EventSubscription<ReviewCommentsChanged>,
    /// A session the fake knows, in `project`.
    pub session: SessionId,
    pub project: ProjectId,
}

pub fn fixture() -> Fixture {
    let sessions = Arc::new(FakeSessions::default());
    let subagents = Arc::new(FakeSubagents::default());
    let files = Arc::new(FakeFiles::default());
    let clock = fixed_clock(1_000);
    let bus = Arc::new(BroadcastEventBus::<ReviewCommentsChanged>::default());
    let events = bus.subscribe();
    let session = SessionId::new();
    let project = ProjectId::new();
    sessions
        .projects
        .lock()
        .expect("lock")
        .insert(session, project);
    let handlers = ReviewHandlers::build(ReviewPorts {
        comments: ReviewCommentStore::in_memory(),
        sessions: sessions.clone(),
        subagents: subagents.clone(),
        files: files.clone(),
        clock: clock.clone(),
        events: bus,
    });
    Fixture {
        handlers,
        sessions,
        subagents,
        files,
        clock,
        events,
        session,
        project,
    }
}

/// A comment of `session` on `src/lib.rs`, new side, lines `start`.. as many as `snippet` has.
pub fn comment_on(
    session: SessionId,
    start: u32,
    snippet: &str,
    body: &str,
) -> AddReviewCommentCommand {
    let lines = u32::try_from(snippet.split('\n').count()).expect("fits");
    AddReviewCommentCommand {
        session_id: session.to_string(),
        subagent_id: None,
        worktree_path: WORKTREE.to_string(),
        file: "src/lib.rs".to_owned(),
        side: DiffSideView::New,
        start_line: start,
        end_line: start + lines - 1,
        snippet: snippet.to_owned(),
        body: body.to_owned(),
    }
}

impl Fixture {
    pub fn add(&self, command: AddReviewCommentCommand) -> ReviewCommentView {
        self.handlers
            .add_review_comment
            .handle(command)
            .expect("added")
    }

    pub fn list(&self, worktree: &str) -> Vec<ReviewCommentView> {
        self.handlers
            .list_review_comments
            .handle(ListReviewCommentsQuery {
                session_id: self.session.to_string(),
                worktree_path: worktree.to_owned(),
            })
            .expect("listed")
    }

    /// The command that sends the review as it reads now: what the user previews and sends.
    pub fn previewed(
        &self,
        worktree: &str,
        subagent: Option<&str>,
        note: Option<&str>,
    ) -> SendReviewCommand {
        let query = PreviewReviewQuery {
            session_id: self.session.to_string(),
            worktree_path: worktree.to_owned(),
            subagent_id: subagent.map(str::to_owned),
            note: note.map(str::to_owned),
        };
        let preview = self
            .handlers
            .preview_review
            .handle(query.clone())
            .expect("previewed");
        SendReviewCommand {
            session_id: query.session_id,
            worktree_path: query.worktree_path,
            subagent_id: query.subagent_id,
            note: query.note,
            previewed_message: preview.message,
        }
    }

    /// The events published since the last call.
    pub fn drain(&mut self) -> Vec<ReviewCommentsChanged> {
        drain(&mut self.events)
    }
}
