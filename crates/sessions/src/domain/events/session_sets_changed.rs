use projects::ProjectId;

/// A session set of the project was saved, updated, renamed, deleted or restored: its list of
/// sets (or what one holds) changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionSetsChanged {
    pub project_id: ProjectId,
}
