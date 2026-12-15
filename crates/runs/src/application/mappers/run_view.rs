use serde::Serialize;

use crate::application::mappers::millis::millis;
use crate::application::mappers::run_status_view::RunStatusView;
use crate::domain::model::run::Run;
use crate::domain::types::run_status::RunStatus;

/// A run, for the UI (the Run panel, the sidebar's Running section).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunView {
    pub id: String,
    pub project_id: String,
    /// The key of its run configuration.
    pub configuration_key: String,
    /// Its configuration's name when it started.
    pub name: String,
    /// The worktree it runs in.
    pub worktree: String,
    /// The session it belongs to (its terminal is that session's).
    pub session_id: String,
    /// The subagent whose worktree it runs, when started from a subagent's context.
    pub subagent_id: Option<String>,
    /// Its current terminal (write and resize it with the Terminal module's commands);
    /// `null` when it could not start.
    pub terminal_id: Option<String>,
    /// The port it was given (in its port variable).
    pub port: Option<u16>,
    /// The URL its output announced (or its pattern found).
    pub url: Option<String>,
    pub status: RunStatusView,
    /// Its process's exit code, once it exited by itself.
    pub exit_code: Option<u32>,
    /// Why it could not start.
    pub failure: Option<String>,
    /// When its current process started (ms since the epoch): the uptime counts from here.
    pub started_at: f64,
    pub ended_at: Option<f64>,
}

impl From<&Run> for RunView {
    fn from(run: &Run) -> Self {
        Self {
            id: run.id().to_string(),
            project_id: run.project_id().to_string(),
            configuration_key: run.configuration().to_string(),
            name: run.name().to_owned(),
            worktree: run.worktree().display().to_string(),
            session_id: run.owner().session_id.to_string(),
            subagent_id: run
                .owner()
                .subagent_id
                .as_ref()
                .map(|agent| agent.as_str().to_owned()),
            terminal_id: run.terminal().map(ToString::to_string),
            port: run.port(),
            url: run.url().map(str::to_owned),
            status: run.status().into(),
            exit_code: match run.status() {
                RunStatus::Exited { code } => Some(*code),
                _ => None,
            },
            failure: match run.status() {
                RunStatus::Failed { message } => Some(message.clone()),
                _ => None,
            },
            started_at: millis(run.started_at()),
            ended_at: run.ended_at().map(millis),
        }
    }
}
