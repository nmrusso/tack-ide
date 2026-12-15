use std::sync::Arc;

use crate::application::commands::start_terminal_command::StartTerminalCommand;
use crate::application::mappers::terminal_view::TerminalView;
use crate::application::ports::pty_exit_listener::PtyExitListener;
use crate::application::ports::pty_host::PtyHost;
use crate::application::ports::shell_preference::ShellPreference;
use crate::application::ports::terminal_output::TerminalOutput;
use crate::application::services::terminal_output_counters::TerminalOutputCounters;
use crate::domain::model::terminal::{Terminal, TerminalId};
use crate::domain::model::terminal_size::TerminalSize;
use crate::domain::model::working_directory::WorkingDirectory;
use crate::domain::repositories::terminal_repository::TerminalRepository;
use crate::domain::types::terminal_error::TerminalError;

/// Starts the command's launch (the shell chosen in Settings, else the user's `$SHELL`, by
/// default) in a PTY; its output goes to
/// `output` (its size counted on the way), its exit to the exit recorder.
///
/// Blocking (opens the PTY, forks and execs): async entry points run it on a blocking thread,
/// which is why it is `Clone`.
#[derive(Clone)]
pub struct StartTerminalHandler {
    repository: Arc<dyn TerminalRepository>,
    pty_host: Arc<dyn PtyHost>,
    exits: Arc<dyn PtyExitListener>,
    counters: Arc<TerminalOutputCounters>,
    shell: Arc<dyn ShellPreference>,
}

impl StartTerminalHandler {
    pub(crate) fn new(
        repository: Arc<dyn TerminalRepository>,
        pty_host: Arc<dyn PtyHost>,
        exits: Arc<dyn PtyExitListener>,
        counters: Arc<TerminalOutputCounters>,
        shell: Arc<dyn ShellPreference>,
    ) -> Self {
        Self {
            repository,
            pty_host,
            exits,
            counters,
            shell,
        }
    }

    pub fn handle(
        &self,
        command: StartTerminalCommand,
        output: Arc<dyn TerminalOutput>,
    ) -> Result<TerminalView, TerminalError> {
        let session_id = command.session_id;
        let size = TerminalSize::new(command.cols, command.rows)?;
        let cwd = WorkingDirectory::new(command.cwd)?;
        let chosen_shell = self.shell.shell();
        let launch = command.launch.with_chosen_shell(chosen_shell);
        let terminal = Terminal::started(TerminalId::new(), session_id, cwd, launch, size);
        // Saved first: a process that exits at once must find its terminal to record the exit.
        self.repository.save(terminal.clone());
        let output = self.counters.count(terminal.id(), output);
        if let Err(error) = self.pty_host.spawn(&terminal, output, self.exits.clone()) {
            self.counters.forget(terminal.id());
            self.repository.remove(terminal.id());
            return Err(error);
        }
        tracing::info!(terminal_id = %terminal.id(), %session_id, "terminal spawned");
        Ok(TerminalView::from(&terminal))
    }
}
