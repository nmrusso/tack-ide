use std::path::Path;
use std::sync::Arc;

use changes::RepoPath;
use projects::ProjectId;
use reviews::wiring::{ReviewCommentStore, ReviewHandlers, ReviewPorts};
use reviews::{
    AddReviewCommentCommand, DiffSideView, ListReviewCommentsQuery, PreviewReviewQuery,
    ReviewCommentStateView, ReviewCommentsChanged, ReviewError, ReviewSessions, ReviewTarget,
    SubagentDirectory, UpdateReviewCommentCommand, WorktreeFiles,
};
use sessions::{InputDelivery, SessionId};
use shared::BroadcastEventBus;
use storage::Database;
use test_support::{
    close_database, fixed_clock, open_migrated_database, reopen_newer_than_app, scratch_dir,
};

use crate::support::{previewed, seed_session};

/// One session in one project; everything sent is taken.
struct OneSession {
    session: SessionId,
    project: ProjectId,
}

impl ReviewSessions for OneSession {
    fn project_of(&self, session_id: SessionId) -> Option<ProjectId> {
        (session_id == self.session).then_some(self.project)
    }

    fn send(&self, _session_id: SessionId, _message: &str) -> Result<InputDelivery, ReviewError> {
        Ok(InputDelivery::Delivered)
    }
}

struct NoSubagents;

impl SubagentDirectory for NoSubagents {
    fn target(&self, _session_id: SessionId, agent_id: &agents::AgentId) -> ReviewTarget {
        ReviewTarget::Subagent {
            agent_id: agent_id.clone(),
            agent_type: None,
            description: None,
        }
    }
}

struct NoFiles;

impl WorktreeFiles for NoFiles {
    fn current_text(&self, _: &Path, _: &RepoPath) -> Result<Option<String>, ReviewError> {
        Ok(None)
    }
}

fn start(database: &Database, session: SessionId, project: ProjectId) -> ReviewHandlers {
    ReviewHandlers::build(ReviewPorts {
        comments: ReviewCommentStore::sqlite(database.pool().clone()),
        sessions: Arc::new(OneSession { session, project }),
        subagents: Arc::new(NoSubagents),
        files: Arc::new(NoFiles),
        clock: fixed_clock(42),
        events: Arc::new(BroadcastEventBus::<ReviewCommentsChanged>::default()),
    })
}

fn add(handlers: &ReviewHandlers, session: SessionId) -> reviews::ReviewCommentView {
    handlers
        .add_review_comment
        .handle(AddReviewCommentCommand {
            session_id: session.to_string(),
            subagent_id: Some("a4a24bec287c0acb5".to_owned()),
            worktree_path: "/work/app/.claude/worktrees/t1".to_owned(),
            file: "src/lib.rs".to_owned(),
            side: DiffSideView::Old,
            start_line: 4,
            end_line: 5,
            snippet: "a\n".to_owned(),
            body: "Why?".to_owned(),
        })
        .expect("added")
}

fn list(handlers: &ReviewHandlers, session: SessionId) -> Vec<reviews::ReviewCommentView> {
    handlers
        .list_review_comments
        .handle(ListReviewCommentsQuery {
            session_id: session.to_string(),
            worktree_path: "/work/app/.claude/worktrees/t1".to_owned(),
        })
        .expect("listed")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn comments_their_edits_and_their_sending_survive_a_restart() {
    let scratch = scratch_dir();
    let (session, project) = (SessionId::new(), ProjectId::new());
    let database = open_migrated_database(scratch.path());
    seed_session(&database, &project.to_string(), &session.to_string());
    let handlers = start(&database, session, project);
    let sent = add(&handlers, session);
    handlers
        .send_review
        .handle(previewed(
            &handlers,
            PreviewReviewQuery {
                session_id: session.to_string(),
                worktree_path: "/work/app/.claude/worktrees/t1".to_owned(),
                subagent_id: None,
                note: None,
            },
        ))
        .expect("sent");
    let draft = add(&handlers, session);
    let edited = handlers
        .update_review_comment
        .handle(UpdateReviewCommentCommand {
            comment_id: draft.id,
            body: "Why, really?".to_owned(),
        })
        .expect("edited");
    let before = list(&handlers, session);
    close_database(database);

    let database = open_migrated_database(scratch.path());
    let after = list(&start(&database, session, project), session);

    assert_eq!(after, before);
    assert_eq!(after.len(), 2);
    let find = |id: &str| after.iter().find(|comment| comment.id == id).expect("kept");
    assert_eq!(find(&sent.id).state, ReviewCommentStateView::Sent);
    assert_eq!(find(&sent.id).sent_at, Some(42.0));
    assert_eq!(find(&edited.id).body, "Why, really?");
    assert_eq!(find(&edited.id).snippet, "a\n");
    assert_eq!(find(&edited.id).side, DiffSideView::Old);
    assert_eq!(
        find(&edited.id).subagent_id.as_deref(),
        Some("a4a24bec287c0acb5")
    );
    close_database(database);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_read_only_database_refuses_new_comments() {
    let scratch = scratch_dir();
    let (session, project) = (SessionId::new(), ProjectId::new());
    let database = open_migrated_database(scratch.path());
    seed_session(&database, &project.to_string(), &session.to_string());
    close_database(database);
    let database = reopen_newer_than_app(scratch.path());

    let refused = start(&database, session, project)
        .add_review_comment
        .handle(AddReviewCommentCommand {
            session_id: session.to_string(),
            subagent_id: None,
            worktree_path: "/work/app".to_owned(),
            file: "a.rs".to_owned(),
            side: DiffSideView::New,
            start_line: 1,
            end_line: 1,
            snippet: "x".to_owned(),
            body: "y".to_owned(),
        });

    assert_eq!(refused, Err(ReviewError::StorageReadOnly));
    close_database(database);
}
