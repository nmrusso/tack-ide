use std::sync::Arc;

use agents::{
    AgentEvent, DetectStalledAgentsCommand, NotifySilentAgentCommand,
    SetAgentNotificationTextsCommand, SilenceNotice,
};
use shared::EventBus;
use test_support::{TIMEOUT, drain, eventually};

use crate::fakes::{AGENT, FakeNotifier, MINUTE, fixture, subscribers_runtime};

#[test]
fn a_subagent_going_silent_is_notified_with_the_ui_text() {
    let fixture = fixture();
    let notifier = Arc::new(FakeNotifier::default());
    let runtime = subscribers_runtime();
    let _subscribers_run_on = runtime.enter();
    fixture
        .handlers
        .notify_silent_agents_with(notifier.clone())
        .expect("subscribed");
    fixture
        .handlers
        .set_agent_notification_texts
        .handle(SetAgentNotificationTextsCommand {
            silent: "Sin actividad hace {minutes} min".to_owned(),
        });
    fixture.launch("toolu_1", AGENT, "Contar archivos", "general-purpose");

    fixture.advance(MINUTE * 3);
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand);

    assert!(
        eventually(TIMEOUT, || !notifier.notices().is_empty()),
        "no notification"
    );
    assert_eq!(
        notifier.notices(),
        [SilenceNotice {
            session_id: fixture.session.to_string(),
            agent_id: AGENT.to_owned(),
            title: "Contar archivos".to_owned(),
            body: "Sin actividad hace 3 min".to_owned(),
        }]
    );
}

#[test]
fn nothing_is_notified_before_the_ui_sets_the_texts() {
    let fixture = fixture();
    let notifier = Arc::new(FakeNotifier::default());
    fixture.launch("toolu_1", AGENT, "Quiet", "general-purpose");
    let mut events = fixture.bus.subscribe();
    fixture.advance(MINUTE * 3);
    fixture
        .handlers
        .detect_stalled_agents
        .handle(DetectStalledAgentsCommand);
    let silence = drain(&mut events)
        .into_iter()
        .find(AgentEvent::is_silence)
        .expect("went silent");

    // What the subscriber runs on that event, here on the test thread: it is done on return.
    fixture
        .handlers
        .notify_silent_agent_with(notifier.clone())
        .handle(NotifySilentAgentCommand {
            run: silence.run().clone(),
        });

    assert!(notifier.notices().is_empty());
}
