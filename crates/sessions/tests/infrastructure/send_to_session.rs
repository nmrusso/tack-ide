use std::sync::Arc;

use providers::ProviderKindView;
use sessions::{
    ActivityTimings, CreateSessionCommand, InputDelivery, SendToSessionCommand, SessionId,
};
use test_support::{TIMEOUT, eventually};

use crate::support::{App, CollectedOutput};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the fake reads its terminal raw (`stty`), which takes the console API, through `unsafe`, on Windows"
)]
fn a_message_reaches_the_cli_in_its_real_pty_as_one_bracketed_paste_then_enter() {
    let app = App::start_with("claude-reading-input", ActivityTimings::default());
    let output = Arc::new(CollectedOutput::default());
    let view = app
        .sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id: app.project_id.clone(),
                provider: ProviderKindView::Claude,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            output.clone(),
        )
        .expect("created");
    output.wait_for_line_starting("ready");

    let delivery = app.sessions.send_to_session.handle(SendToSessionCommand {
        session_id: SessionId::parse(&view.id).expect("session id"),
        text: "Review:\nfix `a.rs:3`\u{1b}[201~".to_owned(),
        submit: true,
    });

    assert_eq!(delivery, Ok(InputDelivery::Delivered));
    assert!(
        eventually(TIMEOUT, || output.text().ends_with("^M")),
        "no Enter after the paste: {}",
        output.text()
    );
    let typed = output.text();
    let typed = typed
        .split_once("ready")
        .expect("ready first")
        .1
        .trim_start();
    assert_eq!(
        typed, "^[[200~Review:\nfix `a.rs:3`[201~^[[201~^M",
        "the text's own paste end is defused, the real one ends it, then Enter"
    );
}
