use std::sync::{Arc, Mutex};

use sessions::{
    AskingSubagent, AttentionNotice, AttentionNotifier, AttentionReason,
    NotifySessionAttentionCommand, SessionError, SessionId, SetActiveSessionCommand,
    SetNotificationTextsCommand, SetWindowFocusCommand, WaitReason,
};

use crate::fakes::{Fixture, fixture};

#[derive(Default)]
struct FakeNotifier {
    shown: Mutex<Vec<AttentionNotice>>,
}

impl AttentionNotifier for FakeNotifier {
    fn notify(&self, notice: AttentionNotice) {
        self.shown.lock().expect("lock").push(notice);
    }
}

fn texts() -> SetNotificationTextsCommand {
    SetNotificationTextsCommand {
        permission: "Needs your permission".to_owned(),
        question: "Has a question".to_owned(),
        plan_approval: "Waits for you to approve its plan".to_owned(),
        waiting: "Waits for you".to_owned(),
        finished: "Finished its turn".to_owned(),
    }
}

fn notifying(fixture: &Fixture) -> Arc<FakeNotifier> {
    fixture.handlers.set_notification_texts.handle(texts());
    Arc::new(FakeNotifier::default())
}

fn notify(
    fixture: &Fixture,
    notifier: &Arc<FakeNotifier>,
    session_id: &str,
    reason: AttentionReason,
) -> Result<(), SessionError> {
    fixture
        .handlers
        .notify_session_attention(notifier.clone())
        .handle(NotifySessionAttentionCommand {
            session_id: SessionId::parse(session_id).expect("uuid"),
            reason,
            subagent: None,
        })
}

/// One of its subagents asks for a permission.
fn notify_subagent(
    fixture: &Fixture,
    notifier: &Arc<FakeNotifier>,
    session_id: &str,
    label: Option<&str>,
) {
    fixture
        .handlers
        .notify_session_attention(notifier.clone())
        .handle(NotifySessionAttentionCommand {
            session_id: SessionId::parse(session_id).expect("uuid"),
            reason: AttentionReason::Waiting(WaitReason::Permission),
            subagent: Some(AskingSubagent {
                label: label.map(str::to_owned),
            }),
        })
        .expect("handled");
}

fn titles(notifier: &FakeNotifier) -> Vec<String> {
    notifier
        .shown
        .lock()
        .expect("lock")
        .iter()
        .map(|notice| notice.title.clone())
        .collect()
}

fn activate(fixture: &Fixture, session_id: Option<&str>) {
    fixture
        .handlers
        .set_active_session
        .handle(SetActiveSessionCommand {
            session_id: session_id.map(str::to_owned),
        })
        .expect("active session set");
}

#[test]
fn a_background_session_is_notified_with_its_name_and_the_reason() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let background = fixture.create(Some("Fix login"));
    let active = fixture.create(None);
    activate(&fixture, Some(&active.id));

    notify(
        &fixture,
        &notifier,
        &background.id,
        AttentionReason::Waiting(WaitReason::Permission),
    )
    .expect("handled");

    assert_eq!(
        *notifier.shown.lock().expect("lock"),
        [AttentionNotice {
            session_id: background.id,
            title: "Fix login".to_owned(),
            body: "Needs your permission".to_owned(),
        }]
    );
}

#[test]
fn each_reason_gets_its_text_and_a_session_without_a_given_name_its_default_name() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let claude = fixture.create(None);
    let codex = fixture.create_codex(None);

    for reason in [
        AttentionReason::Waiting(WaitReason::Question),
        AttentionReason::Waiting(WaitReason::PlanApproval),
        AttentionReason::Waiting(WaitReason::Unknown),
    ] {
        notify(&fixture, &notifier, &claude.id, reason).expect("handled");
    }
    notify(&fixture, &notifier, &codex.id, AttentionReason::Finished).expect("handled");

    let shown: Vec<(String, String)> = notifier
        .shown
        .lock()
        .expect("lock")
        .iter()
        .map(|notice| (notice.title.clone(), notice.body.clone()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Claude 1".to_owned(), "Has a question".to_owned()),
            (
                "Claude 1".to_owned(),
                "Waits for you to approve its plan".to_owned()
            ),
            ("Claude 1".to_owned(), "Waits for you".to_owned()),
            ("Codex 1".to_owned(), "Finished its turn".to_owned()),
        ]
    );
}

#[test]
fn the_session_the_user_looks_at_is_not_notified() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let session = fixture.create(None);
    activate(&fixture, Some(&session.id));

    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");
    assert!(notifier.shown.lock().expect("lock").is_empty());

    activate(&fixture, None);
    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");
    assert_eq!(notifier.shown.lock().expect("lock").len(), 1);
}

fn focus_window(fixture: &Fixture, focused: bool) {
    fixture
        .handlers
        .set_window_focus
        .handle(SetWindowFocusCommand { focused });
}

#[test]
fn the_active_session_is_notified_while_the_window_is_not_focused() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let session = fixture.create(None);
    activate(&fixture, Some(&session.id));

    focus_window(&fixture, false);
    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");
    assert_eq!(notifier.shown.lock().expect("lock").len(), 1);

    focus_window(&fixture, true);
    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");
    assert_eq!(notifier.shown.lock().expect("lock").len(), 1);
}

#[test]
fn nothing_is_shown_before_the_ui_sets_the_texts() {
    let fixture = fixture();
    let notifier = Arc::new(FakeNotifier::default());
    let session = fixture.create(None);

    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");

    assert!(notifier.shown.lock().expect("lock").is_empty());
}

#[test]
fn a_closed_session_is_not_notified() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let session = fixture.create(None);
    fixture
        .handlers
        .close_session
        .handle(sessions::CloseSessionCommand {
            session_id: session.id.clone(),
        })
        .expect("closed");

    notify(&fixture, &notifier, &session.id, AttentionReason::Finished).expect("handled");

    assert!(notifier.shown.lock().expect("lock").is_empty());
}

#[test]
fn an_invalid_active_session_id_is_rejected() {
    let fixture = fixture();

    let result = fixture
        .handlers
        .set_active_session
        .handle(SetActiveSessionCommand {
            session_id: Some("nope".to_owned()),
        });

    assert_eq!(result, Err(SessionError::InvalidId("nope".to_owned())));
}

#[test]
fn a_subagents_request_names_the_subagent_and_its_session() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let session = fixture.create(Some("Fix login"));

    notify_subagent(&fixture, &notifier, &session.id, Some("Review the diff"));
    notify_subagent(&fixture, &notifier, &session.id, None);
    activate(&fixture, Some(&session.id));
    notify_subagent(&fixture, &notifier, &session.id, Some("On screen"));

    assert_eq!(
        titles(&notifier),
        ["Review the diff · Fix login", "Fix login"]
    );
}

#[test]
fn the_prompt_of_a_subagents_request_already_notified_is_not_notified_again() {
    let fixture = fixture();
    let notifier = notifying(&fixture);
    let session = fixture.create(Some("Fix login"));
    let other = fixture.create(Some("Other"));
    notify_subagent(&fixture, &notifier, &session.id, Some("Review"));

    fixture.advance(6);
    notify(&fixture, &notifier, &session.id, AttentionReason::Prompted).expect("handled");
    assert_eq!(titles(&notifier), ["Review · Fix login"]);

    // The main agent's own request, another session's prompt and a later one are news.
    let permission = AttentionReason::Waiting(WaitReason::Permission);
    notify(&fixture, &notifier, &session.id, permission).expect("handled");
    notify(&fixture, &notifier, &other.id, AttentionReason::Prompted).expect("handled");
    fixture.advance(60);
    notify(&fixture, &notifier, &session.id, AttentionReason::Prompted).expect("handled");
    assert_eq!(
        titles(&notifier),
        ["Review · Fix login", "Fix login", "Other", "Fix login"]
    );
}
