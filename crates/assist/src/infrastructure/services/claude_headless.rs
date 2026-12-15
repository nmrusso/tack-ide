use std::path::PathBuf;
use std::sync::Arc;

use shared::ProcessEnvironment;

use crate::application::ports::assist_engine::{AssistEngine, EngineReport};
use crate::domain::types::assist_error::AssistError;
use crate::domain::types::engine_event::EngineEvent;
use crate::domain::types::engine_run::EngineRun;
use crate::infrastructure::mappers::claude_stream_line::ClaudeStreamLine;
use crate::infrastructure::mappers::cli_failure::CliIdentity;
use crate::infrastructure::mappers::relative_to::relative_to;
use crate::infrastructure::services::cli_process::{CliEnd, CliListener, CliProcess, CliRun};

const CLAUDE: CliIdentity = CliIdentity {
    name: "Claude Code",
    binary: "claude",
    login_hint: "Run `claude` in a terminal and log in with /login",
};

/// The tools the assistant may use: reading and searching, never writing nor running anything.
const READ_ONLY_TOOLS: &str = "Read,Grep,Glob";
const WRITING_TOOLS: &str = "Edit,Write,NotebookEdit,Bash";

/// `AssistEngine` on the user's Claude Code, headless (verified on `claude 2.1.346`):
///
/// `claude -p --output-format stream-json --verbose --include-partial-messages
/// --no-session-persistence --permission-mode dontAsk --tools Read,Grep,Glob[,Skill]
/// --allowedTools Read,Grep,Glob[,Skill] --disallowedTools Edit,Write,NotebookEdit,Bash
/// --strict-mcp-config [--safe-mode] [--model <model>]`, the prompt on stdin, in the worktree
/// root.
///
/// - Read-only: only the read/search tools exist (`--tools`), only they are allowed and nothing
///   else is asked (`dontAsk` denies it), no MCP server is loaded.
/// - Project context (CLAUDE.md, skills — then `Skill` is allowed too — and the project's
///   settings, hooks included) loads as usual; without it, and always in a folder the user does
///   not trust, `--safe-mode` leaves every customization out (auth and the model still work).
/// - Not saved as a session (`claude --resume` never lists it).
/// - Text deltas stream as `Text`; tool uses as `Tool` (paths relative to the root); the
///   `result` line is the answer, or the failure when it is an error.
pub(crate) struct ClaudeHeadless {
    process: CliProcess,
}

impl ClaudeHeadless {
    pub(crate) fn new(
        program: impl Into<PathBuf>,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        Self {
            process: CliProcess::new(program, environment),
        }
    }

    fn args(run: &EngineRun) -> Vec<String> {
        let tools = if run.loads_project_context() {
            format!("{READ_ONLY_TOOLS},Skill")
        } else {
            READ_ONLY_TOOLS.to_owned()
        };
        let mut args: Vec<String> = [
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--no-session-persistence",
            "--permission-mode",
            "dontAsk",
            "--tools",
            &tools,
            "--allowedTools",
            &tools,
            "--disallowedTools",
            WRITING_TOOLS,
            "--strict-mcp-config",
        ]
        .map(str::to_owned)
        .to_vec();
        if !run.loads_project_context() {
            args.push("--safe-mode".to_owned());
        }
        if let Some(model) = &run.model {
            args.extend(["--model".to_owned(), model.clone()]);
        }
        args
    }
}

impl AssistEngine for ClaudeHeadless {
    fn start(&self, run: EngineRun, report: EngineReport) -> Result<(), AssistError> {
        let listener = ClaudeListener {
            report,
            cwd: run.cwd.clone(),
            timeout_secs: run.timeout.as_secs(),
            saw_delta: false,
            result: None,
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
            .map_err(|error| CLAUDE.not_started(error))
    }
}

struct ClaudeListener {
    report: EngineReport,
    cwd: PathBuf,
    timeout_secs: u64,
    /// Text arrived as deltas: complete messages repeat it.
    saw_delta: bool,
    result: Option<(bool, String)>,
}

impl CliListener for ClaudeListener {
    fn line(&mut self, line: &str) {
        match ClaudeStreamLine::parse(line) {
            ClaudeStreamLine::TextDelta(text) => {
                self.saw_delta = true;
                (self.report)(EngineEvent::Text(text));
            }
            ClaudeStreamLine::Message { texts, tools } => {
                if !self.saw_delta {
                    for text in texts {
                        (self.report)(EngineEvent::Text(text));
                    }
                }
                for (tool, target) in tools {
                    let target = target.map(|target| relative_to(&self.cwd, &target));
                    (self.report)(EngineEvent::Tool { tool, target });
                }
            }
            ClaudeStreamLine::Result { is_error, text } => self.result = Some((is_error, text)),
            ClaudeStreamLine::Other => {}
        }
    }

    fn end(self: Box<Self>, end: CliEnd) {
        let event = match (end, self.result) {
            (CliEnd::Cancelled, _) => EngineEvent::Failed(CLAUDE.cancelled()),
            (CliEnd::TimedOut, _) => EngineEvent::Failed(CLAUDE.timed_out(self.timeout_secs)),
            (CliEnd::Exited { .. }, Some((false, answer))) => EngineEvent::Finished(answer),
            (CliEnd::Exited { .. }, Some((true, message))) => {
                EngineEvent::Failed(CLAUDE.failure(&message))
            }
            (CliEnd::Exited { code, stderr, .. }, None) => {
                EngineEvent::Failed(CLAUDE.no_answer(code, &stderr))
            }
        };
        (self.report)(event);
    }
}
