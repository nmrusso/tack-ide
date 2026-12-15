use std::sync::{Arc, Mutex};

use agents::SilenceNotice;
use sessions::{AttentionNotice, AttentionNotifier};

/// The app's one OS notifier (the Session module's), played by a recorder.
#[derive(Default)]
struct RecordingNotifier {
    shown: Mutex<Vec<AttentionNotice>>,
}

impl AttentionNotifier for RecordingNotifier {
    fn notify(&self, notice: AttentionNotice) {
        self.shown.lock().expect("lock").push(notice);
    }
}

#[test]
fn a_silent_subagent_is_notified_through_the_session_notifier() {
    let os = Arc::new(RecordingNotifier::default());

    agents::wiring::silence_notifier(os.clone()).notify(SilenceNotice {
        session_id: "session-1".to_owned(),
        agent_id: "agent-1".to_owned(),
        title: "Bash: pnpm test".to_owned(),
        body: "No activity for 12 min".to_owned(),
    });

    // Clicking it brings the subagent's session to the front, like any session notification.
    assert_eq!(
        *os.shown.lock().expect("lock"),
        [AttentionNotice {
            session_id: "session-1".to_owned(),
            title: "Bash: pnpm test".to_owned(),
            body: "No activity for 12 min".to_owned(),
        }]
    );
}
