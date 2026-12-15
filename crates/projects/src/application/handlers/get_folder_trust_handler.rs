use crate::application::mappers::folder_trust_view::FolderTrustView;
use crate::application::queries::get_folder_trust_query::GetFolderTrustQuery;
use crate::application::services::folder_trust_rules::FolderTrustRules;
use crate::application::validations::absolute_project_path::absolute_project_path;
use crate::domain::types::project_error::ProjectError;

/// Whether a folder is trusted and the project that decides it (`FolderTrustRules`). Fails only
/// for a relative path. Blocking (filesystem, sometimes git).
#[derive(Clone)]
pub struct GetFolderTrustHandler {
    rules: FolderTrustRules,
}

impl GetFolderTrustHandler {
    pub(crate) fn new(rules: FolderTrustRules) -> Self {
        Self { rules }
    }

    pub fn handle(&self, query: GetFolderTrustQuery) -> Result<FolderTrustView, ProjectError> {
        let folder = absolute_project_path(&query.path)?;
        Ok(FolderTrustView::from(self.rules.deciding(&folder).as_ref()))
    }
}
