use crate::fakes::{asked, asked_bash, bash_input, inbox, other_session};

#[test]
fn every_sessions_requests_oldest_first() {
    let inbox = inbox();
    inbox.record(asked_bash("r-2", 2_000));
    inbox.record(asked(
        other_session(),
        "r-1",
        1_000,
        "Bash",
        bash_input(),
        None,
    ));
    inbox.record(asked_bash("r-3", 3_000));

    assert_eq!(inbox.pending_ids(), ["r-1", "r-2", "r-3"]);
}
