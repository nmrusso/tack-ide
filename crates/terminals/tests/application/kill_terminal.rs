use terminals::{KillTerminalCommand, TerminalId};

use crate::fakes::{PtyCall, fixture, not_found, spawned};

fn kill(terminal_id: &str) -> KillTerminalCommand {
    KillTerminalCommand {
        terminal_id: terminal_id.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn kills_a_running_terminal() {
    let fixture = fixture();
    let id = spawned(&fixture);

    fixture
        .handlers
        .kill_terminal
        .handle(kill(&id))
        .expect("killed");

    assert_eq!(
        fixture.host.calls(),
        vec![PtyCall::Kill(TerminalId::parse(&id).expect("uuid"))]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn killing_an_exited_terminal_does_nothing() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.exit(0, 0);

    let result = fixture.handlers.kill_terminal.handle(kill(&id));

    assert_eq!(result, Ok(()));
    assert!(fixture.host.calls().is_empty());
}

#[test]
fn an_unknown_terminal_is_not_found() {
    let fixture = fixture();
    let unknown = TerminalId::new().to_string();

    let result = fixture.handlers.kill_terminal.handle(kill(&unknown));

    assert_eq!(result, Err(not_found(&unknown)));
}
