use terminals::{TerminalError, TerminalId, WriteTerminalCommand};

use crate::fakes::{PtyCall, fixture, not_found, not_running, spawned};

fn write(terminal_id: &str, data: &str) -> WriteTerminalCommand {
    WriteTerminalCommand {
        terminal_id: terminal_id.to_owned(),
        data: data.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn forwards_the_input_bytes_to_the_pty() {
    let fixture = fixture();
    let id = spawned(&fixture);

    fixture
        .handlers
        .write_terminal
        .handle(write(&id, "echo hi\r"))
        .expect("written");

    assert_eq!(
        fixture.host.calls(),
        vec![PtyCall::Write(
            TerminalId::parse(&id).expect("uuid"),
            b"echo hi\r".to_vec()
        )]
    );
}

#[test]
fn an_unknown_terminal_is_not_found() {
    let fixture = fixture();
    let unknown = TerminalId::new().to_string();

    let result = fixture.handlers.write_terminal.handle(write(&unknown, "x"));

    assert_eq!(result, Err(not_found(&unknown)));
}

#[test]
fn a_malformed_id_is_invalid() {
    let fixture = fixture();

    let result = fixture.handlers.write_terminal.handle(write("bad", "x"));

    assert_eq!(result, Err(TerminalError::InvalidId("bad".to_owned())));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_exited_terminal_is_not_running() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.exit(0, 0);

    let result = fixture.handlers.write_terminal.handle(write(&id, "x"));

    assert_eq!(result, Err(not_running(&id)));
    assert!(fixture.host.calls().is_empty());
}
