use terminals::{CountTerminalOutputQuery, TerminalError};

use crate::fakes::{RecordingOutput, fixture, not_found, spawned, start_command};

fn count(fixture: &crate::fakes::Fixture, terminal_id: &str) -> Result<u64, TerminalError> {
    fixture
        .handlers
        .count_terminal_output
        .handle(CountTerminalOutputQuery {
            terminal_id: terminal_id.to_owned(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_new_terminal_has_printed_nothing() {
    let fixture = fixture();
    let id = spawned(&fixture);

    assert_eq!(count(&fixture, &id), Ok(0));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn counts_the_bytes_a_terminal_printed_and_still_hands_them_to_its_output() {
    let fixture = fixture();
    let output = std::sync::Arc::new(RecordingOutput::default());
    let id = fixture
        .handlers
        .start_terminal
        .handle(start_command(), output.clone())
        .expect("spawned")
        .id;

    fixture.host.print(0, b"hello ");
    fixture.host.print(0, b"world");

    assert_eq!(count(&fixture, &id), Ok(11));
    assert_eq!(
        output.chunks.lock().expect("lock").concat(),
        b"hello world".to_vec()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn each_terminal_has_its_own_count() {
    let fixture = fixture();
    let first = spawned(&fixture);
    let second = spawned(&fixture);

    fixture.host.print(1, b"abc");

    assert_eq!(count(&fixture, &first), Ok(0));
    assert_eq!(count(&fixture, &second), Ok(3));
}

#[test]
fn an_unknown_or_invalid_terminal_is_an_error() {
    let fixture = fixture();
    let unknown = "00000000-0000-4000-8000-000000000009";

    assert_eq!(count(&fixture, unknown), Err(not_found(unknown)));
    assert_eq!(
        count(&fixture, "nope"),
        Err(TerminalError::InvalidId("nope".to_owned()))
    );
}
