//! The agents commands are registered and reachable through the app's invoke handler (mock
//! runtime), wired to the real Agents module as in `run()`: hooks published on the activity bus
//! become subagents, whose transcript (a temp file) is read back as readable entries.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use agents::wiring::{
    AgentHandlers, AgentPorts, stall_thresholds, transcript_reader, transcript_watcher,
};
use agents::{AgentEvent, SessionWorktrees};
use providers::wiring::activity_source;
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
};
use serde_json::{Value, json};
use shared::{BroadcastEventBus, EventBus, SessionId, SystemClock, Timestamp};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use test_support::{ScratchDir, TIMEOUT, eventually, eventually_some, scratch_dir};

/// A scratch dir holding a session's subagents folder.
fn session_scratch() -> ScratchDir {
    let scratch = scratch_dir();
    scratch.folder("session-1/subagents");
    scratch
}

fn session_transcript(scratch: &ScratchDir) -> PathBuf {
    scratch.path().join("session-1.jsonl")
}

/// No session's worktrees are known: subagents get no active worktree.
struct NoWorktrees;

impl SessionWorktrees for NoWorktrees {
    fn worktree_containing(&self, _session_id: SessionId, _paths: &[PathBuf]) -> Option<PathBuf> {
        None
    }
}

fn app_window(activity: Arc<BroadcastEventBus<ActivityReported>>) -> WebviewWindow<MockRuntime> {
    // As `run()` wires it, without the Session and Project modules.
    let agents = AgentHandlers::build(AgentPorts {
        transcripts: transcript_reader(),
        watcher: transcript_watcher(Duration::from_secs(1)),
        worktrees: Arc::new(NoWorktrees),
        thresholds: stall_thresholds(&settings::wiring::SettingsHandlers::in_memory()),
        clock: Arc::new(SystemClock),
        events: Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    });
    // As `run()` does: the subscribers run on Tauri's runtime.
    let runtime = tauri::async_runtime::handle();
    let _subscribers_run_on = runtime.inner().enter();
    agents
        .start_event_handlers(activity_source(activity).as_ref())
        .expect("subscribed");
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(agents)
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

fn invoke(window: &WebviewWindow<MockRuntime>, command: &str, args: Value) -> Result<Value, Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().expect("valid url"),
            body: InvokeBody::Json(args),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        },
    )
    .map(|body| body.deserialize().expect("json reply"))
}

fn hook(session: SessionId, transcript: &Path, hook: ClaudeHook) -> ActivityReported {
    ActivityReported {
        session_id: session,
        at: Timestamp::from_millis(1_800_000_000_000),
        fired: None,
        activity: ProviderActivity::Claude(ClaudeHookEvent {
            claude_session_id: Some("session-1".to_owned()),
            transcript_path: Some(transcript.to_path_buf()),
            cwd: None,
            hook,
        }),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn subagents_are_listed_and_their_transcript_read() {
    let scratch = session_scratch();
    let transcript = session_transcript(&scratch);
    scratch.write(
        "session-1/subagents/agent-a1.jsonl",
        format!(
            "{}\n",
            json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": "Hi" }] } })
        ),
    );
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let window = app_window(activity.clone());
    let session = SessionId::new();

    activity.publish(hook(
        session,
        &transcript,
        ClaudeHook::PreToolUse(ClaudeToolUse {
            tool_name: "Agent".to_owned(),
            tool_use_id: Some("toolu_1".to_owned()),
            tool_input: json!({ "description": "Say hi", "subagent_type": "general-purpose" }),
            subagent: None,
            paths: Vec::new(),
        }),
    ));
    activity.publish(hook(
        session,
        &transcript,
        ClaudeHook::SubagentStart(ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: Some("general-purpose".to_owned()),
        }),
    ));

    let query = json!({ "query": { "sessionId": session.to_string() } });
    let listed = eventually_some(TIMEOUT, || {
        let listed = invoke(&window, "list_session_agents", query.clone()).expect("listed");
        listed
            .as_array()
            .is_some_and(|agents| !agents.is_empty())
            .then_some(listed)
    })
    .expect("the subagent is listed");
    assert_eq!(listed[0]["id"], "a1");
    assert_eq!(listed[0]["description"], "Say hi");
    assert_eq!(listed[0]["status"], json!({ "state": "running" }));

    let page = invoke(
        &window,
        "read_agent_transcript",
        json!({ "query": { "sessionId": session.to_string(), "agentId": "a1" } }),
    )
    .expect("read");
    assert_eq!(
        page,
        json!({
            "fromLine": 0,
            "nextLine": 1,
            "entries": [{ "kind": "assistantText", "line": 0, "text": "Hi" }]
        })
    );

    let unwatched = invoke(
        &window,
        "unwatch_agent_transcript",
        json!({ "command": { "sessionId": session.to_string(), "agentId": "a1" } }),
    );
    assert_eq!(unwatched, Ok(Value::Null));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_unknown_subagent_is_rejected_with_its_kind() {
    let window = app_window(Arc::new(BroadcastEventBus::<ActivityReported>::default()));
    let error = invoke(
        &window,
        "read_agent_transcript",
        json!({ "query": { "sessionId": SessionId::new().to_string(), "agentId": "nobody" } }),
    )
    .expect_err("rejected");
    assert_eq!(error["kind"], "notFound");

    let error = invoke(
        &window,
        "list_session_agents",
        json!({ "query": { "sessionId": "not-a-uuid" } }),
    )
    .expect_err("rejected");
    assert_eq!(error["kind"], "invalidInput");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_finished_subagent_is_cleared_and_a_running_one_is_not() {
    let scratch = session_scratch();
    let transcript = session_transcript(&scratch);
    let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
    let window = app_window(activity.clone());
    let session = SessionId::new();
    let started = |id: &str| {
        hook(
            session,
            &transcript,
            ClaudeHook::SubagentStart(ClaudeSubagent {
                agent_id: id.to_owned(),
                agent_type: Some("Explore".to_owned()),
            }),
        )
    };
    activity.publish(started("a1"));
    activity.publish(started("a2"));
    activity.publish(hook(
        session,
        &transcript,
        ClaudeHook::SubagentStop {
            subagent: ClaudeSubagent {
                agent_id: "a1".to_owned(),
                agent_type: Some("Explore".to_owned()),
            },
            last_assistant_message: Some("Done".to_owned()),
            agent_transcript_path: None,
        },
    ));
    let query = json!({ "query": { "sessionId": session.to_string() } });
    let finished = |listed: &Value| {
        listed
            .as_array()
            .is_some_and(|agents| agents.iter().any(|a| a["status"]["state"] == "done"))
    };
    assert!(
        eventually(TIMEOUT, || finished(
            &invoke(&window, "list_session_agents", query.clone()).expect("listed")
        )),
        "a1 is done"
    );

    let error = invoke(
        &window,
        "dismiss_agent",
        json!({ "command": { "sessionId": session.to_string(), "agentId": "a2" } }),
    )
    .expect_err("a running subagent stays");
    assert_eq!(error["kind"], "stillRunning");

    let cleared = invoke(
        &window,
        "dismiss_finished_agents",
        json!({ "command": { "sessionId": session.to_string() } }),
    );
    assert_eq!(cleared, Ok(json!(["a1"])));
    let listed = invoke(&window, "list_session_agents", query).expect("listed");
    let ids: Vec<&Value> = listed
        .as_array()
        .expect("list")
        .iter()
        .map(|a| &a["id"])
        .collect();
    assert_eq!(ids, [&json!("a2")]);

    let again = invoke(
        &window,
        "dismiss_agent",
        json!({ "command": { "sessionId": session.to_string(), "agentId": "a1" } }),
    );
    assert_eq!(again, Ok(Value::Null));
}
