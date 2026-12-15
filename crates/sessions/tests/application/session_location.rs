use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use sessions::wiring::{SessionHandlers, SessionPorts};
use sessions::{
    BranchLookup, ReportSessionActivityCommand, ReportedActivity, SessionActivity, SessionError,
    SessionId, SessionLocationQuery,
};

use crate::fakes::{Fixture, ROOT, fixture, fixture_with};

const WORKTREE: &str = "/work/app/.claude/worktrees/m1";

fn millis(fixture: &Fixture) -> f64 {
    shared::Clock::now(fixture.clock.as_ref()).as_millis() as f64
}

/// `session`'s main agent reports working in `cwd`, its hook about `tool`.
fn moved(fixture: &Fixture, session: &sessions::SessionView, cwd: &str, tool: Option<&str>) {
    fixture.advance(1);
    fixture
        .handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: session.provider_session_id.clone(),
                cwd: Some(PathBuf::from(cwd)),
                tool: tool.map(str::to_owned),
                at: shared::Clock::now(fixture.clock.as_ref()),
                fired: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");
}

/// Branches checked out by folder; any other folder has none (not a repo, detached).
#[derive(Default)]
struct FakeBranches(Mutex<HashMap<PathBuf, String>>);

impl FakeBranches {
    fn checkout(&self, folder: &str, branch: &str) {
        self.0
            .lock()
            .expect("lock")
            .insert(PathBuf::from(folder), branch.to_owned());
    }
}

impl BranchLookup for FakeBranches {
    fn current_branch(&self, folder: &Path) -> Option<String> {
        self.0.lock().expect("lock").get(folder).cloned()
    }
}

/// The fixture, with branches from `branches`.
fn with_branches(branches: Arc<FakeBranches>) -> Fixture {
    fixture_with(|ports| SessionPorts { branches, ..ports })
}

fn located(handlers: &SessionHandlers, session_id: &str) -> serde_json::Value {
    let view = handlers
        .session_location
        .handle(SessionLocationQuery {
            session_id: session_id.to_owned(),
        })
        .expect("located");
    serde_json::to_value(view).expect("json")
}

#[test]
fn a_session_is_located_at_its_launch_folder_with_its_branch() {
    let branches = Arc::new(FakeBranches::default());
    branches.checkout(ROOT, "main");
    let fixture = with_branches(branches);
    let handlers = fixture.handlers.clone();
    let session = fixture.create(None);

    assert_eq!(
        located(&handlers, &session.id),
        serde_json::json!({
            "cwd": ROOT,
            "branch": "main",
            "source": { "kind": "launched" },
            "since": millis(&fixture),
        })
    );
}

#[test]
fn it_follows_the_folder_its_cli_reports_and_a_folder_without_a_branch_has_null() {
    let branches = Arc::new(FakeBranches::default());
    let fixture = with_branches(branches.clone());
    let handlers = fixture.handlers.clone();
    let session = fixture.create(None);
    let worktree = "/work/app/.claude/worktrees/m1";
    handlers
        .report_session_activity
        .handle(ReportSessionActivityCommand {
            report: ReportedActivity {
                session_id: SessionId::parse(&session.id).expect("id"),
                provider_session_id: None,
                cwd: Some(PathBuf::from(worktree)),
                at: shared::Clock::now(fixture.clock.as_ref()),
                fired: None,
                tool: None,
                activity: SessionActivity::Working,
            },
        })
        .expect("reported");

    assert_eq!(
        located(&handlers, &session.id)["cwd"],
        serde_json::json!(worktree)
    );
    assert_eq!(
        located(&handlers, &session.id)["branch"],
        serde_json::Value::Null
    );
    branches.checkout(worktree, "m1");
    assert_eq!(located(&handlers, &session.id)["branch"], "m1");
}

#[test]
fn an_unknown_session_is_not_found() {
    let fixture = fixture();
    let unknown = SessionId::new().to_string();

    assert_eq!(
        fixture
            .handlers
            .session_location
            .handle(SessionLocationQuery {
                session_id: unknown.clone(),
            })
            .map(|_| ()),
        Err(SessionError::SessionNotFound(
            SessionId::parse(&unknown).expect("uuid")
        ))
    );
}

#[test]
fn its_own_agent_cd_ing_into_a_worktree_moves_it_and_says_so() {
    let fixture = fixture();
    let session = fixture.create(None);

    moved(&fixture, &session, WORKTREE, Some("Bash"));

    let location = located(&fixture.handlers, &session.id);
    assert_eq!(location["cwd"], WORKTREE);
    assert_eq!(
        location["source"],
        serde_json::json!({ "kind": "agent", "tool": "Bash" })
    );
    assert_eq!(location["since"], serde_json::json!(millis(&fixture)));
}

#[test]
fn entering_a_worktree_moves_it_and_leaving_it_brings_it_back() {
    let fixture = fixture();
    let session = fixture.create(None);

    moved(&fixture, &session, WORKTREE, Some("EnterWorktree"));
    assert_eq!(located(&fixture.handlers, &session.id)["cwd"], WORKTREE);

    moved(&fixture, &session, ROOT, Some("ExitWorktree"));
    let location = located(&fixture.handlers, &session.id);
    assert_eq!(location["cwd"], ROOT);
    assert_eq!(
        location["source"],
        serde_json::json!({ "kind": "agent", "tool": "ExitWorktree" })
    );
}

#[test]
fn a_restart_puts_it_back_where_it_was_launched() {
    let fixture = fixture();
    let session = fixture.create(None);
    moved(&fixture, &session, WORKTREE, Some("Bash"));
    fixture.advance(1);

    fixture
        .handlers
        .restart_session
        .handle(
            sessions::RestartSessionCommand {
                session_id: session.id.clone(),
                cols: 80,
                rows: 24,
            },
            crate::fakes::output(),
        )
        .expect("restarted");

    let location = located(&fixture.handlers, &session.id);
    assert_eq!(location["cwd"], ROOT);
    assert_eq!(
        location["source"],
        serde_json::json!({ "kind": "launched" })
    );
    assert_eq!(location["since"], serde_json::json!(millis(&fixture)));
    assert_eq!(fixture.view(&session.id).active_worktree, None);
}
