//! Use cases of the Terminal module against in-memory fakes of the PTY port.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod count_terminal_output;
mod errors;
mod fakes;
mod find_terminal_directory;
mod kill_all_terminals;
mod kill_terminal;
mod resize_terminal;
mod start_terminal;
mod terminal_exit;
mod terminal_processes;
mod write_terminal;
