//! `TerminalExited` (the Terminal module) → `RecordRunExit` (a terminal that is no run's
//! changes nothing), on the blocking pool (it waits for the runs' registry lock).

use shared::{EventSubscription, SharedError, Subscriber};
use terminals::TerminalExited;

use crate::application::commands::record_run_exit_command::RecordRunExitCommand;
use crate::application::handlers::record_run_exit_handler::RecordRunExitHandler;
use crate::domain::types::terminal_ref::TerminalRef;

/// Runs on the current Tokio runtime until the bus closes.
pub(crate) fn start(
    exits: EventSubscription<TerminalExited>,
    record: RecordRunExitHandler,
) -> Result<Subscriber, SharedError> {
    exits.spawn_subscriber("runs: terminal exits", move |exit| {
        record.handle(RecordRunExitCommand {
            terminal: TerminalRef::new(exit.terminal_id.to_string()),
            exit_code: exit.exit_code,
        });
    })
}
