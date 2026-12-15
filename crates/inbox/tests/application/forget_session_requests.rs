use inbox::ForgetSessionRequestsCommand;

use crate::fakes::{asked, asked_bash, bash_input, inbox, session, subagent};

#[test]
fn a_closed_session_drops_its_requests_and_releases_their_hooks() {
    let mut inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(asked(
        session(),
        "r-2",
        1_001,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));
    inbox.changes();

    inbox
        .handlers
        .forget_session_requests
        .handle(ForgetSessionRequestsCommand {
            session_id: session(),
        });

    assert!(inbox.pending_ids().is_empty());
    assert_eq!(
        inbox.decisions.sent(),
        [("r-1".to_owned(), None), ("r-2".to_owned(), None)]
    );
    assert_eq!(inbox.changes().len(), 1);
}
