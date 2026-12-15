use agents::AgentId;
use projects::ProjectId;
use sessions::SessionId;

use crate::domain::model::preview::PreviewId;
use crate::domain::model::run::RunId;
use crate::domain::types::run_error::RunError;

pub(crate) fn project_id(text: &str) -> Result<ProjectId, RunError> {
    ProjectId::parse(text).map_err(|_| RunError::InvalidId(text.to_owned()))
}

pub(crate) fn session_id(text: &str) -> Result<SessionId, RunError> {
    SessionId::parse(text).map_err(|_| RunError::InvalidId(text.to_owned()))
}

pub(crate) fn run_id(text: &str) -> Result<RunId, RunError> {
    RunId::parse(text).map_err(|_| RunError::InvalidId(text.to_owned()))
}

pub(crate) fn preview_id(text: &str) -> Result<PreviewId, RunError> {
    PreviewId::parse(text).map_err(|_| RunError::InvalidId(text.to_owned()))
}

pub(crate) fn agent_id(text: &str) -> Result<AgentId, RunError> {
    AgentId::parse(text).map_err(|_| RunError::InvalidId(text.to_owned()))
}
