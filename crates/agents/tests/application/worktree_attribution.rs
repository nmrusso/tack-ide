//! A subagent's active worktree: the worktree of its session's project its most recent tool
//! call working in one did.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use agents::SessionWorktrees;
use agents::wiring::AgentPorts;
use providers::ClaudeHook;
use serde_json::json;
use shared::SessionId;

use crate::fakes::{AGENT, Fixture, fixture, fixture_with, tool_in};

const ROOT: &str = "/tmp/spike/repo";
const ALPHA: &str = "/tmp/spike/repo/.claude/worktrees/alpha";

/// The worktrees of each session's project, as told.
#[derive(Default)]
struct FakeWorktrees(Mutex<HashMap<SessionId, Vec<PathBuf>>>);

impl SessionWorktrees for FakeWorktrees {
    /// The Project module's rule, simplified: the last path in a worktree, the longest prefix.
    fn worktree_containing(&self, session_id: SessionId, paths: &[PathBuf]) -> Option<PathBuf> {
        let worktrees = self
            .0
            .lock()
            .expect("lock")
            .get(&session_id)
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
}

fn with_worktrees() -> Fixture {
    let worktrees = Arc::new(FakeWorktrees::default());
    let fixture = fixture_with(|ports| AgentPorts {
        worktrees: worktrees.clone(),
        ..ports
    });
    worktrees.0.lock().expect("lock").insert(
        fixture.session,
        vec![PathBuf::from(ROOT), PathBuf::from(ALPHA)],
    );
    fixture
}

/// A subagent's tool call working on `paths` (as the Provider module decoded them).
fn run(fixture: &Fixture, tool_use_id: &str, tool: &str, paths: &[&str]) {
    let mut call = tool_in(AGENT, tool_use_id, tool, json!({}));
    call.paths = paths.iter().map(PathBuf::from).collect();
    fixture.hook(ClaudeHook::PreToolUse(call));
}

#[test]
fn a_subagents_tool_call_in_a_worktree_makes_it_its_active_one() {
    let mut fixture = with_worktrees();
    fixture.launch("toolu_1", AGENT, "Fix", "general-purpose");
    assert_eq!(fixture.only_agent().active_worktree, None);

    run(
        &fixture,
        "toolu_2",
        "Edit",
        &["/tmp/spike/repo/.claude/worktrees/alpha/src/lib.rs"],
    );

    assert_eq!(fixture.only_agent().active_worktree.as_deref(), Some(ALPHA));
    assert_eq!(fixture.event_kinds(), ["started", "updated"]);
}

#[test]
fn the_most_recent_path_in_a_worktree_decides_and_paths_outside_every_worktree_do_not() {
    let fixture = with_worktrees();
    fixture.launch("toolu_1", AGENT, "Fix", "general-purpose");

    run(
        &fixture,
        "toolu_2",
        "Bash",
        &[
            "/tmp/spike/repo/src",
            "/tmp/spike/repo/.claude/worktrees/alpha",
        ],
    );
    assert_eq!(fixture.only_agent().active_worktree.as_deref(), Some(ALPHA));

    run(&fixture, "toolu_3", "Read", &["/etc/hosts"]);
    assert_eq!(fixture.only_agent().active_worktree.as_deref(), Some(ALPHA));

    run(&fixture, "toolu_4", "Grep", &["/tmp/spike/repo/src"]);
    assert_eq!(fixture.only_agent().active_worktree.as_deref(), Some(ROOT));
}

#[test]
fn without_worktrees_a_subagent_has_no_active_worktree() {
    let fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Fix", "general-purpose");

    run(
        &fixture,
        "toolu_2",
        "Edit",
        &["/tmp/spike/repo/.claude/worktrees/alpha/src/lib.rs"],
    );

    assert_eq!(fixture.only_agent().active_worktree, None);
}
