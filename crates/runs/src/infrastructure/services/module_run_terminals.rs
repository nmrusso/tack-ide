use std::sync::Arc;

use shared::FailureCause;
use terminals::wiring::TerminalHandlers;
use terminals::{KillTerminalCommand, StartTerminalCommand, TerminalLaunch, TerminalOutput};

use crate::application::ports::run_output::RunOutput;
use crate::application::ports::run_terminals::RunTerminals;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_launch::RunLaunch;
use crate::domain::types::terminal_ref::TerminalRef;

/// `RunTerminals` on the Terminal module's contract (`StartTerminal` with a program launch,
/// `KillTerminal`): a run is a plain terminal of its session.
pub(crate) struct ModuleRunTerminals {
    terminals: TerminalHandlers,
}

impl ModuleRunTerminals {
    pub(crate) fn new(terminals: TerminalHandlers) -> Self {
        Self { terminals }
    }
}

/// A run's output as the Terminal module's output port.
struct RunOutputBridge(Arc<dyn RunOutput>);

impl TerminalOutput for RunOutputBridge {
    fn send(&self, chunk: Vec<u8>) {
        self.0.send(chunk);
    }

    fn process_ended(&self) {
        self.0.process_ended();
    }
}

impl RunTerminals for ModuleRunTerminals {
    fn spawn(
        &self,
        launch: &RunLaunch,
        output: Arc<dyn RunOutput>,
    ) -> Result<TerminalRef, RunError> {
        let terminal = self
            .terminals
            .start_terminal
            .handle(
                StartTerminalCommand {
                    session_id: launch.session_id,
                    cwd: launch.cwd.display().to_string(),
                    cols: launch.cols,
                    rows: launch.rows,
                    launch: TerminalLaunch::Program {
                        program: launch.program.clone(),
                        args: launch.args.clone(),
                        env: launch.env.clone(),
                    },
                },
                Arc::new(RunOutputBridge(output)),
            )
            .map_err(|error| RunError::Terminal(FailureCause::new(error)))?;
        Ok(TerminalRef::new(terminal.id))
    }

    fn kill(&self, terminal: &TerminalRef) -> Result<(), RunError> {
        self.terminals
            .kill_terminal
            .handle(KillTerminalCommand {
                terminal_id: terminal.to_string(),
            })
            .map_err(|error| RunError::Terminal(FailureCause::new(error)))
    }
}
