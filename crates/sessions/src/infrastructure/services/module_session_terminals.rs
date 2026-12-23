use std::path::PathBuf;
use std::sync::Arc;

use providers::wiring::ProviderHandlers;
use providers::{PlanLaunchQuery, ProviderError};
use terminals::wiring::TerminalHandlers;
use terminals::{
    CountTerminalOutputQuery, FindTerminalDirectoryQuery, FindTerminalProcessQuery,
    KillTerminalCommand, StartTerminalCommand, TerminalError, TerminalLaunch, WriteTerminalCommand,
};

use crate::application::ports::session_output::SessionOutput;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::domain::types::launch_failure::LaunchFailure;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::session_launch::SessionLaunch;
use crate::domain::types::terminal_ref::TerminalRef;
use crate::infrastructure::mappers::non_utf8_path::NonUtf8Path;
use crate::infrastructure::services::session_output_bridge::SessionOutputBridge;
use shared::FailureCause;

/// `SessionTerminals` on the Provider and Terminal modules, through their contracts only: the
/// `PlanLaunch` query builds the CLI's command line (new or resumed session), `StartTerminal`
/// runs it in a PTY, `WriteTerminal` types into it, `KillTerminal` ends it, `CountTerminalOutput`
/// reads its output activity, `FindTerminalDirectory` where its process works now and
/// `FindTerminalProcess` its pid. The Terminal module takes paths as text: a folder or program
/// that is not UTF-8 fails the launch instead of being passed on lossily.
pub(crate) struct ModuleSessionTerminals {
    providers: ProviderHandlers,
    terminals: TerminalHandlers,
}

impl ModuleSessionTerminals {
    pub(crate) fn new(providers: ProviderHandlers, terminals: TerminalHandlers) -> Self {
        Self {
            providers,
            terminals,
        }
    }
}

impl SessionTerminals for ModuleSessionTerminals {
    fn start(
        &self,
        launch: &SessionLaunch,
        output: Arc<dyn SessionOutput>,
    ) -> Result<TerminalRef, SessionError> {
        if !launch.cwd.is_dir() {
            return Err(SessionError::launch_failed(LaunchFailure::CwdMissing {
                path: launch.cwd.clone(),
            }));
        }
        let planned = self
            .providers
            .plan_launch
            .handle(PlanLaunchQuery {
                mode: launch.mode,
                kind: launch.provider,
                cwd: launch.cwd.clone(),
                provider_session_id: launch.provider_session_id.clone(),
                conversation_seen: launch.conversation_seen,
                name: launch.name.clone(),
                options: Some(launch.options.clone()),
            })
            .map_err(|error| match error {
                ProviderError::NotInstalled(provider) => {
                    SessionError::launch_failed(LaunchFailure::ProviderNotInstalled { provider })
                }
                other => spawn_failed(other),
            })?;
        let cwd = NonUtf8Path::text_of(&planned.cwd).map_err(spawn_failed)?;
        let program = NonUtf8Path::text_of(&planned.program).map_err(spawn_failed)?;
        let terminal = self
            .terminals
            .start_terminal
            .handle(
                StartTerminalCommand {
                    session_id: launch.session_id,
                    cwd: cwd.to_owned(),
                    cols: launch.cols,
                    rows: launch.rows,
                    launch: TerminalLaunch::Program {
                        program: program.to_owned(),
                        args: planned.args,
                        env: planned.env,
                    },
                },
                Arc::new(SessionOutputBridge::new(output)),
            )
            .map_err(spawn_failed)?;
        Ok(TerminalRef::new(terminal.id))
    }

    fn write(&self, terminal: &TerminalRef, data: &str) -> Result<(), SessionError> {
        self.terminals
            .write_terminal
            .handle(WriteTerminalCommand {
                terminal_id: terminal.as_str().to_owned(),
                data: data.to_owned(),
            })
            .map_err(|error| SessionError::InputFailed(FailureCause::new(error)))
    }

    fn stop(&self, terminal: &TerminalRef) -> Result<(), SessionError> {
        let killed = self.terminals.kill_terminal.handle(KillTerminalCommand {
            terminal_id: terminal.as_str().to_owned(),
        });
        match killed {
            Ok(()) | Err(TerminalError::NotFound(_) | TerminalError::NotRunning(_)) => Ok(()),
            Err(error) => Err(SessionError::StopFailed(FailureCause::new(error))),
        }
    }

    fn output_bytes(&self, terminal: &TerminalRef) -> Option<u64> {
        self.terminals
            .count_terminal_output
            .handle(CountTerminalOutputQuery {
                terminal_id: terminal.as_str().to_owned(),
            })
            .ok()
    }

    fn current_directory(&self, terminal: &TerminalRef) -> Option<PathBuf> {
        self.terminals
            .find_terminal_directory
            .handle(FindTerminalDirectoryQuery {
                terminal_id: terminal.as_str().to_owned(),
            })
            .ok()
            .flatten()
    }

    fn process_id(&self, terminal: &TerminalRef) -> Option<u32> {
        self.terminals
            .find_terminal_process
            .handle(FindTerminalProcessQuery {
                terminal_id: terminal.as_str().to_owned(),
            })
            .ok()
            .flatten()
    }
}

/// The CLI could not be started because of `error` (its command line or its terminal): the
/// session's failure tells its whole chain, and the error keeps it as its cause.
fn spawn_failed(error: impl std::error::Error + Send + Sync + 'static) -> SessionError {
    SessionError::LaunchFailed {
        failure: LaunchFailure::spawn_failed(shared::error_chain(&error)),
        cause: Some(FailureCause::new(error)),
    }
}
