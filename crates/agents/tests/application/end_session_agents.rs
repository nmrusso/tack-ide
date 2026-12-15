use std::sync::Arc;

use agents::{
    DetectStalledAgentsCommand, EndSessionAgentsCommand, SetAgentNotificationTextsCommand,
};
use providers::{ClaudeHook, HookStamp};
use serde_json::json;
use shared::{Clock, EventBus};

use crate::fakes::{AGENT, FakeNotifier, Fixture, MINUTE, fixture, reported, subagent};

fn end(fixture: &Fixture) -> usize {
    fixture
        .handlers
        .end_session_agents
        .handle(EndSessionAgentsCommand {
            session_id: fixture.session,
        })
}

#[test]
fn a_session_whose_cli_stopped_fails_its_running_subagents_once() {
    let mut fixture = fixture();
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    fixture.event_kinds();

    let ended = end(&fixture);

    assert_eq!(ended, 1);
    assert_eq!(
        serde_json::to_value(fixture.only_agent().status).expect("json"),
        json!({ "state": "failed", "reason": "session ended" })
    );
    assert_eq!(fixture.event_kinds(), ["finished"]);
    assert_eq!(end(&fixture), 0, "nothing left running");
    assert!(fixture.event_kinds().is_empty());
}

#[test]
fn a_session_without_subagents_ends_none() {
    let fixture = fixture();

    assert_eq!(end(&fixture), 0);
}

#[test]
fn a_silence_detected_before_the_session_ended_is_not_notified() {
    let fixture = fixture();
    let notifier = Arc::new(FakeNotifier::default());
    fixture
        .handlers
        .set_agent_notification_texts
        .handle(SetAgentNotificationTextsCommand {
            silent: "Quiet for {minutes} min".to_owned(),
        });
    fixture.launch("toolu_1", AGENT, "Count", "general-purpose");
    let mut events = fixture.bus.subscribe();
    fixture.advance(MINUTE * 3);
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand);
    let silence = events.try_recv().expect("bus").expect("went silent");
    end(&fixture);

    fixture
        .handlers
        .notify_silent_agent_with(notifier.clone())
        .handle(agents::NotifySilentAgentCommand {
            run: silence.run().clone(),
        });

    assert!(notifier.notices().is_empty(), "the run is no longer silent");
}

#[test]
fn a_hook_fired_before_the_last_applied_one_is_stale() {
    let fixture = fixture();
    let now = fixture.clock.now();
    let stamped = |hook, seq| {
        let mut activity = reported(fixture.session, now, hook);
        activity.fired = Some(HookStamp { fired_at: now, seq });
        activity
    };
    fixture
        .handlers
        .record_agent_activity
        .handle(agents::RecordAgentActivityCommand {
            activity: stamped(
                ClaudeHook::SubagentStart(subagent(AGENT, "general-purpose")),
                2,
            ),
        });
    fixture
        .handlers
        .record_agent_activity
        .handle(agents::RecordAgentActivityCommand {
            activity: stamped(
                ClaudeHook::SubagentStart(subagent("a-late", "general-purpose")),
                1,
            ),
        });

    let ids: Vec<String> = fixture.agents().into_iter().map(|agent| agent.id).collect();
    assert_eq!(ids, [AGENT.to_owned()]);
}
