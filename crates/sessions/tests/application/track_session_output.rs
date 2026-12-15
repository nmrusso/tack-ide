use serde_json::json;
use sessions::{AttentionReason, SessionActivity, SessionEvent};

use crate::fakes::{fixture, status_json, terminal};

#[test]
fn a_codex_session_works_while_its_terminal_prints_and_is_idle_after_3_quiet_seconds() {
    let fixture = fixture();
    let codex = fixture.create_codex(None);

    fixture.terminals.print(&terminal(1), 512);
    fixture.track_output();
    assert_eq!(
        status_json(&fixture.view(&codex.id)),
        json!({ "state": "working" })
    );

    fixture.advance(2);
    fixture.track_output();
    assert_eq!(
        status_json(&fixture.view(&codex.id)),
        json!({ "state": "working" })
    );

    fixture.advance(1);
    fixture.track_output();
    assert_eq!(
        status_json(&fixture.view(&codex.id)),
        json!({ "state": "idle" })
    );
}

#[test]
fn a_long_quiet_codex_turn_asks_for_attention_when_it_ends() {
    let mut fixture = fixture();
    let codex = fixture.create_codex(None);
    fixture.terminals.print(&terminal(1), 1);
    fixture.track_output();
    for _ in 0..40 {
        fixture.advance(1);
        fixture.terminals.print(&terminal(1), 1);
        fixture.track_output();
    }
    fixture.drain();

    fixture.advance(3);
    fixture.track_output();

    let attention = fixture.drain().into_iter().find_map(|event| match event {
        SessionEvent::AttentionRequested(requested) => Some(requested),
        _ => None,
    });
    assert_eq!(attention.map(|a| a.reason), Some(AttentionReason::Finished));
    assert_eq!(
        status_json(&fixture.view(&codex.id)),
        json!({ "state": "idle" })
    );
}

#[test]
fn a_claude_session_follows_its_output_only_until_its_first_hook() {
    let fixture = fixture();
    let claude = fixture.create(None);

    fixture.terminals.print(&terminal(1), 900);
    fixture.track_output();
    assert_eq!(
        status_json(&fixture.view(&claude.id)),
        json!({ "state": "working" })
    );

    fixture.report(&claude, SessionActivity::Idle);
    fixture.advance(5);
    fixture.terminals.print(&terminal(1), 10);
    fixture.track_output();

    assert_eq!(
        status_json(&fixture.view(&claude.id)),
        json!({ "state": "idle" })
    );
}

#[test]
fn a_session_that_printed_nothing_stays_running() {
    let fixture = fixture();
    let codex = fixture.create_codex(None);

    fixture.advance(60);
    fixture.track_output();

    assert_eq!(
        status_json(&fixture.view(&codex.id)),
        json!({ "state": "running" })
    );
}

#[test]
fn exited_sessions_are_left_alone() {
    let mut fixture = fixture();
    let codex = fixture.create_codex(None);
    fixture.exit(&codex, &terminal(1), 0);
    fixture.drain();

    fixture.terminals.print(&terminal(1), 20);
    fixture.track_output();

    assert!(fixture.drain().is_empty());
}

#[test]
fn a_poll_that_changes_no_status_publishes_nothing_and_keeps_the_session_as_it_was() {
    let mut fixture = fixture();
    let codex = fixture.create_codex(None);
    fixture.terminals.print(&terminal(1), 512);
    fixture.track_output();
    fixture.drain();
    let working = fixture.view(&codex.id);

    fixture.advance(1);
    fixture.terminals.print(&terminal(1), 64);
    fixture.track_output();
    fixture.track_output();

    assert!(fixture.drain().is_empty());
    assert_eq!(fixture.view(&codex.id), working);
}
