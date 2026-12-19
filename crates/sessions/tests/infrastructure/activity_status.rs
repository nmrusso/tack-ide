//! Session status end to end: hook frames through the app's real socket listener, and a real
//! PTY's output activity, into the status of a session running a fake CLI.

use std::sync::Arc;
use std::time::Duration;

use providers::ProviderKindView;
use serde_json::{Value, json};
use sessions::{
    ActivityTimings, CreateSessionCommand, ListOpenSessionsQuery, SessionEvent, SessionStatus,
    SessionView,
};

use crate::hook_frames::{HookSocket, claude, codex};
use test_support::{TIMEOUT, eventually};

use crate::support::{App, CollectedOutput};

const OUTPUT_POLL: Duration = Duration::from_millis(50);

fn timings() -> ActivityTimings {
    ActivityTimings {
        quiet_before_idle: Duration::from_millis(300),
        spinner_quiet_before_idle: Duration::from_secs(60),
        finished_after: Duration::from_secs(30),
    }
}

fn tracking() -> (App, HookSocket) {
    tracking_with(timings())
}

fn tracking_with(timings: ActivityTimings) -> (App, HookSocket) {
    let hooks = HookSocket::start();
    let mut app = App::start_with("fake_claude_interactive.sh", timings);
    {
        let _runtime = tauri::async_runtime::handle().inner().enter();
        app.sessions
            .start_activity_tracking_from(hooks.feed.as_ref())
            .expect("activity tracking started");
    }
    app.output_tracking = Some(
        app.sessions
            .start_output_tracking(OUTPUT_POLL)
            .expect("output tracking started"),
    );
    (app, hooks)
}

fn create(app: &App, provider: ProviderKindView) -> SessionView {
    app.sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            Arc::new(CollectedOutput::default()),
        )
        .expect("created")
}

fn status(app: &App, id: &str) -> Value {
    let open = app
        .sessions
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});
    let session = open.iter().find(|session| session.id == id).expect("open");
    serde_json::to_value(&session.status).expect("json")
}

fn becomes(app: &App, id: &str, expected: Value) {
    assert!(
        eventually(TIMEOUT, || status(app, id) == expected),
        "expected {expected}, still {}",
        status(app, id)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn claude_hooks_through_the_socket_drive_its_session_status() {
    let (app, hooks) = tracking();
    let session = create(&app, ProviderKindView::Claude);

    hooks.send("claude", &session.id, &claude("user_prompt_submit"));
    becomes(&app, &session.id, json!({ "state": "working" }));
    hooks.send(
        "claude",
        &session.id,
        &claude("notification_permission_prompt"),
    );
    becomes(
        &app,
        &session.id,
        json!({ "state": "waiting", "reason": "permission" }),
    );
    hooks.send("claude", &session.id, &claude("post_tool_use_agent"));
    becomes(&app, &session.id, json!({ "state": "working" }));
    hooks.send("claude", &session.id, &claude("stop"));
    becomes(&app, &session.id, json!({ "state": "idle" }));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_working_claude_whose_terminal_goes_silent_turns_idle() {
    // Esc interrupts a turn without any hook; the fake CLI prints nothing after its banner.
    let (mut app, hooks) = tracking_with(ActivityTimings {
        spinner_quiet_before_idle: Duration::from_millis(400),
        ..timings()
    });
    let session = create(&app, ProviderKindView::Claude);
    // Before its first hook its banner is work, then the quiet spell is idle.
    becomes_by_event(&mut app, &session.id, SessionStatus::Idle);

    hooks.send("claude", &session.id, &claude("user_prompt_submit"));

    becomes_by_event(&mut app, &session.id, SessionStatus::Working);
    becomes_by_event(&mut app, &session.id, SessionStatus::Idle);
}

fn becomes_by_event(app: &mut App, id: &str, expected: SessionStatus) {
    app.wait_for_event(|event| match event {
        SessionEvent::StatusChanged(changed)
            if changed.session_id.to_string() == id && changed.status == expected =>
        {
            Some(())
        }
        _ => None,
    });
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_end_of_another_claude_session_does_not_end_this_one() {
    let (app, hooks) = tracking();
    let session = create(&app, ProviderKindView::Claude);
    hooks.send("claude", &session.id, &claude("user_prompt_submit"));
    becomes(&app, &session.id, json!({ "state": "working" }));

    // Recorded from a real run: its `session_id` is another CLI session's.
    hooks.send("claude", &session.id, &claude("session_end"));
    hooks.send("claude", &session.id, &claude("stop"));

    becomes(&app, &session.id, json!({ "state": "idle" }));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn after_clear_the_session_follows_the_new_claude_conversation() {
    let (app, hooks) = tracking();
    let session = create(&app, ProviderKindView::Claude);
    let new_id = "0b9e7c2d-1a3f-4c5e-9d8b-7a6f5e4d3c2b";
    let mut cleared = claude("session_start");
    cleared["source"] = json!("clear");
    cleared["session_id"] = json!(new_id);

    hooks.send("claude", &session.id, &claude("user_prompt_submit"));
    hooks.send("claude", &session.id, &cleared);

    assert!(
        eventually(TIMEOUT, || provider_session_id(&app, &session.id)
            .as_deref()
            == Some(new_id)),
        "still {:?}",
        provider_session_id(&app, &session.id)
    );
    let mut ended = claude("session_end");
    ended["session_id"] = json!(new_id);
    hooks.send("claude", &session.id, &ended);
    becomes(&app, &session.id, json!({ "state": "exited", "code": 0 }));
}

fn provider_session_id(app: &App, id: &str) -> Option<String> {
    app.sessions
        .list_open_sessions
        .handle(ListOpenSessionsQuery {})
        .into_iter()
        .find(|session| session.id == id)
        .and_then(|session| session.provider_session_id)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_codex_session_works_while_its_terminal_prints_then_turns_idle() {
    let (mut app, hooks) = tracking();
    let session = create(&app, ProviderKindView::Codex);

    // Its first output (the fake prints a line) is work.
    app.wait_for_event(|event| match event {
        SessionEvent::StatusChanged(changed) if changed.session_id.to_string() == session.id => {
            (changed.status == SessionStatus::Working).then_some(())
        }
        _ => None,
    });
    becomes(&app, &session.id, json!({ "state": "idle" }));

    // Its `notify` after a turn changes nothing more.
    let sentinel = create(&app, ProviderKindView::Claude);
    hooks.send("codex", &session.id, &codex("agent_turn_complete"));
    // Handled after it (one connection at a time, one subscriber, in order).
    let mut ended = claude("session_end");
    ended["session_id"] = json!(sentinel.provider_session_id);
    hooks.send("claude", &sentinel.id, &ended);
    becomes(&app, &sentinel.id, json!({ "state": "exited", "code": 0 }));
    assert_eq!(status(&app, &session.id), json!({ "state": "idle" }));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn activity_of_a_session_the_app_does_not_have_is_ignored() {
    let (app, hooks) = tracking();
    let session = create(&app, ProviderKindView::Claude);

    hooks.send(
        "claude",
        &sessions::SessionId::new().to_string(),
        &claude("user_prompt_submit"),
    );
    hooks.send("claude", &session.id, &claude("stop"));

    becomes(&app, &session.id, json!({ "state": "idle" }));
}
