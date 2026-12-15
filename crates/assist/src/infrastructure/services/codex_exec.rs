use std::path::PathBuf;
use std::sync::Arc;

use shared::ProcessEnvironment;

use crate::application::ports::assist_engine::{AssistEngine, EngineReport};
use crate::domain::types::assist_error::AssistError;
use crate::domain::types::engine_event::EngineEvent;
use crate::domain::types::engine_run::EngineRun;
use crate::infrastructure::mappers::cli_failure::CliIdentity;
use crate::infrastructure::mappers::codex_event_line::CodexEventLine;
use crate::infrastructure::services::cli_process::{CliEnd, CliListener, CliProcess, CliRun};

const CODEX: CliIdentity = CliIdentity {
    name: "Codex",
    binary: "codex",
    login_hint: "Run `codex login` in a terminal",
};

/// `AssistEngine` on the user's Codex, non-interactive (verified on `codex-cli 0.169.0`):
///
/// `codex exec --json --color never --sandbox read-only --skip-git-repo-check --ephemeral
/// --cd <root> [--model <model>] [-c project_doc_max_bytes=0] -`, the prompt on stdin.
///
/// - Read-only: its shell commands run in the read-only sandbox; nothing is approved.
/// - Not saved as a session (`--ephemeral`: no rollout file, so the Provider module never takes
///   it for a session's).
/// - Without project context (always so in a folder the user does not trust), AGENTS.md is not
///   read (`project_doc_max_bytes=0`). No flag here ignores the project's `.codex/` folder:
///   by its documentation, Codex skips it in a folder the user did not trust in Codex itself.
/// - Agent messages stream as `Text` (the last one is the answer); commands, MCP tools and web
///   searches as `Tool`. A failed turn is the failure (an `error` event alone may be a retry).
pub(crate) struct CodexExec {
    process: CliProcess,
}

impl CodexExec {
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        Self {
            process: CliProcess::new(program, environment),
        }
    }

    fn args(run: &EngineRun) -> Vec<String> {
        let mut args: Vec<String> = [
            "exec",
            "--json",
            "--color",
            "never",
            "--sandbox",
            "read-only",
            "--skip-git-repo-check",
            "--ephemeral",
            "--cd",
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(run.cwd.to_string_lossy().into_owned());
        if let Some(model) = &run.model {
            args.extend(["--model".to_owned(), model.clone()]);
        }
        if !run.loads_project_context() {
            args.extend(["-c".to_owned(), "project_doc_max_bytes=0".to_owned()]);
        }
        args.push("-".to_owned());
        args
    }
}

impl AssistEngine for CodexExec {
    fn start(&self, run: EngineRun, report: EngineReport) -> Result<(), AssistError> {
        let listener = CodexListener {
            report,
            timeout_secs: run.timeout.as_secs(),
            answer: None,
            completed: false,
            failed: None,
            last_error: None,
        };
        let cli_run = CliRun {
            args: Self::args(&run),
            restrict_git: run.is_in_an_untrusted_root(),
            cwd: run.cwd,
            stdin: run.prompt,
            timeout: run.timeout,
            cancellation: run.cancellation,
        };
        self.process
            .start(cli_run, Box::new(listener))
            .map_err(|error| CODEX.not_started(error))
    }
}

struct CodexListener {
    report: EngineReport,
    timeout_secs: u64,
    answer: Option<String>,
    completed: bool,
    failed: Option<String>,
    last_error: Option<String>,
}

impl CliListener for CodexListener {
    fn line(&mut self, line: &str) {
        match CodexEventLine::parse(line) {
            CodexEventLine::AgentMessage(text) => {
                let shown = if self.answer.is_some() {
                    format!("\n\n{text}")
                } else {
                    text.clone()
                };
                (self.report)(EngineEvent::Text(shown));
                self.answer = Some(text);
            }
            CodexEventLine::Tool { tool, target } => {
                (self.report)(EngineEvent::Tool { tool, target });
            }
            CodexEventLine::TurnCompleted => self.completed = true,
            CodexEventLine::TurnFailed(message) => self.failed = Some(message),
            CodexEventLine::Error(message) => self.last_error = Some(message),
            CodexEventLine::Other => {}
        }
    }

    fn end(self: Box<Self>, end: CliEnd) {
        let event = match end {
            CliEnd::Cancelled => EngineEvent::Failed(CODEX.cancelled()),
            CliEnd::TimedOut => EngineEvent::Failed(CODEX.timed_out(self.timeout_secs)),
            CliEnd::Exited {
                success,
                code,
                stderr,
            } => match (self.failed, self.answer) {
                (Some(message), _) => EngineEvent::Failed(CODEX.failure(&message)),
                (None, Some(answer)) if self.completed || success => EngineEvent::Finished(answer),
                (None, _) => match self.last_error {
                    Some(message) => EngineEvent::Failed(CODEX.failure(&message)),
                    None => EngineEvent::Failed(CODEX.no_answer(code, &stderr)),
                },
            },
        };
        (self.report)(event);
    }
}
