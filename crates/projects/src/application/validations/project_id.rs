use crate::domain::model::project::ProjectId;
use crate::domain::types::project_error::ProjectError;

/// A project id sent by the UI.
pub(crate) fn project_id(raw: &str) -> Result<ProjectId, ProjectError> {
    ProjectId::parse(raw).map_err(|_| ProjectError::InvalidId(raw.to_owned()))
}
