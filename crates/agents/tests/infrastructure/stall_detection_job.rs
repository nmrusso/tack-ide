use std::sync::Arc;
use std::time::Duration;

use agents::wiring::{
    AgentHandlers, AgentPorts, stall_thresholds, transcript_reader, transcript_watcher,
};
use agents::{AgentEvent, FindSessionAgentsQuery, RecordAgentActivityCommand};
use providers::{ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ProviderActivity};
use shared::{BroadcastEventBus, Clock, EventBus, FixedClock, SessionId, Timestamp};
use test_support::{TIMEOUT, eventually};

#[test]
fn the_job_flags_a_silent_subagent_on_its_own() {
    let clock = Arc::new(FixedClock::new(Timestamp::from_millis(1_800_000_000_000)));
    let bus = Arc::new(BroadcastEventBus::<AgentEvent>::default());
    let mut events = bus.subscribe();
    let handlers = AgentHandlers::build(AgentPorts::with_defaults(
        transcript_reader(),
        transcript_watcher(Duration::from_secs(1)),
        clock.clone(),
        bus,
    ));
    let session = SessionId::new();
    handlers
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: ActivityReported {
                session_id: session,
                at: clock.now(),
                fired: None,
                activity: ProviderActivity::Claude(ClaudeHookEvent {
                    claude_session_id: None,
                    // No transcript on disk: silence comes from the hooks alone.
                    transcript_path: Some("/nonexistent/session.jsonl".into()),
                    cwd: None,
                    hook: ClaudeHook::SubagentStart(ClaudeSubagent {
                        agent_id: "a1".to_owned(),
                        agent_type: None,
                    }),
                }),
            },
        });
    clock.advance(Duration::from_secs(4 * 60));

    let job = handlers
        .start_stall_detection(Duration::from_millis(20))
        .expect("job");

    let mut kinds = Vec::new();
    assert!(
        eventually(TIMEOUT, || {
            while let Ok(Some(event)) = events.try_recv() {
                kinds.push(event.kind());
            }
            kinds.contains(&"stalled")
        }),
        "{kinds:?}"
    );
    job.stop();
    job.stop();

    let listed = handlers.find_session_agents.handle(FindSessionAgentsQuery {
        session_id: session,
    });
    assert_eq!(
        serde_json::to_value(&listed[0].status).expect("json")["state"],
        "silent"
    );
}

#[test]
fn the_silence_threshold_of_settings_applies() {
    let clock = Arc::new(FixedClock::new(Timestamp::from_millis(1_800_000_000_000)));
    let bus = Arc::new(BroadcastEventBus::<AgentEvent>::default());
    let settings = settings::wiring::SettingsHandlers::in_memory();
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                stall_silent_after_secs: Some(60),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("threshold saved");
    let handlers = AgentHandlers::build(AgentPorts {
        thresholds: stall_thresholds(&settings),
        ..AgentPorts::with_defaults(
            transcript_reader(),
            transcript_watcher(Duration::from_secs(1)),
            clock.clone(),
            bus,
        )
    });
    let session = SessionId::new();
    handlers
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: ActivityReported {
                session_id: session,
                at: clock.now(),
                fired: None,
                activity: ProviderActivity::Claude(ClaudeHookEvent {
                    claude_session_id: None,
                    transcript_path: Some("/nonexistent/session.jsonl".into()),
                    cwd: None,
                    hook: ClaudeHook::SubagentStart(ClaudeSubagent {
                        agent_id: "a1".to_owned(),
                        agent_type: None,
                    }),
                }),
            },
        });
    // Past the user's minute, well under the default three.
    clock.advance(Duration::from_secs(90));

    let flagged = handlers
        .detect_stalled_agents
        .handle(agents::DetectStalledAgentsCommand);

    assert_eq!(flagged, 1);
}
