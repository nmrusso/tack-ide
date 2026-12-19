use std::path::PathBuf;

use terminals::{FindTerminalDirectoryQuery, TerminalError};

use crate::fakes::{fixture, not_found, spawned};

fn find(
    fixture: &crate::fakes::Fixture,
    terminal_id: &str,
) -> Result<Option<PathBuf>, TerminalError> {
    fixture
        .handlers
        .find_terminal_directory
        .handle(FindTerminalDirectoryQuery {
            terminal_id: terminal_id.to_owned(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_folder_its_process_works_in_now() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.move_to(0, "/work/app/.claude/worktrees/x");

    assert_eq!(
        find(&fixture, &id),
        Ok(Some(PathBuf::from("/work/app/.claude/worktrees/x")))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unknown_when_the_host_cannot_tell() {
    let fixture = fixture();
    let id = spawned(&fixture);

    assert_eq!(find(&fixture, &id), Ok(None));
}

#[test]
fn an_unknown_terminal_is_an_error() {
    let fixture = fixture();
    let missing = "00000000-0000-4000-8000-000000000009";

    assert_eq!(find(&fixture, missing), Err(not_found(missing)));
}
