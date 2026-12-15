use crate::domain::model::project::{Project, ProjectId};
use crate::domain::model::project_root::ProjectRoot;
use crate::domain::types::project_error::ProjectError;

/// Port: where projects live, open and closed. Reads see every project saved, by this run or a
/// previous one. A save that cannot be persisted changes nothing and fails with
/// `StorageReadOnly` (the database only accepts reads) or `Storage`.
pub(crate) trait ProjectRepository: Send + Sync {
    fn save(&self, project: Project) -> Result<(), ProjectError>;
    fn get(&self, id: ProjectId) -> Option<Project>;
    fn find_by_root(&self, root: &ProjectRoot) -> Option<Project>;
    fn all(&self) -> Vec<Project>;
}
