use terminals::KillAllTerminalsCommand;

use crate::fakes::{PtyCall, fixture, spawned};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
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
