use terminals::KillAllTerminalsCommand;

use crate::fakes::{PtyCall, fixture, spawned};

#[test]
fn ends_every_pty_of_the_host() {
    let fixture = fixture();
    spawned(&fixture);
    spawned(&fixture);

    let killed = fixture
        .handlers
        .kill_all_terminals
        .handle(KillAllTerminalsCommand);

    assert_eq!(killed, 2);
    assert_eq!(fixture.host.calls(), vec![PtyCall::KillAll]);
}
