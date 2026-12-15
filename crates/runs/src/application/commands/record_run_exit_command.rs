use crate::domain::types::terminal_ref::TerminalRef;

/// A terminal ended (the Terminal module's `TerminalExited`): the run it belongs to, if any,
/// ended. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRunExitCommand {
    pub terminal: TerminalRef,
    pub exit_code: u32,
}
