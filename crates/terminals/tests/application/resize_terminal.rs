use terminals::{ResizeTerminalCommand, TerminalError, TerminalId};

use crate::fakes::{PtyCall, fixture, not_running, spawned};

fn resize(terminal_id: &str, cols: u16, rows: u16) -> ResizeTerminalCommand {
    ResizeTerminalCommand {
        terminal_id: terminal_id.to_owned(),
        cols,
        rows,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn gives_the_pty_the_new_cols_and_rows() {
    let fixture = fixture();
    let id = spawned(&fixture);

    fixture
        .handlers
        .resize_terminal
        .handle(resize(&id, 120, 40))
        .expect("resized");

    assert_eq!(
        fixture.host.calls(),
        vec![PtyCall::Resize(
            TerminalId::parse(&id).expect("uuid"),
            120,
            40
        )]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn rejects_an_invalid_size() {
    let fixture = fixture();
    let id = spawned(&fixture);

    let result = fixture.handlers.resize_terminal.handle(resize(&id, 120, 0));

    assert!(matches!(
        result,
        Err(TerminalError::InvalidSize { rows: 0, .. })
    ));
    assert!(fixture.host.calls().is_empty());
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

    let result = fixture
        .handlers
        .resize_terminal
        .handle(resize(&id, 100, 30));

    assert_eq!(result, Err(not_running(&id)));
    assert!(fixture.host.calls().is_empty());
}
