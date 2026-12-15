use crate::application::mappers::run_view::RunView;
use crate::application::queries::list_runs_query::ListRunsQuery;
use crate::application::services::run_registry::RunRegistry;

/// Every run of this app's run (all projects), oldest first.
#[derive(Clone)]
pub struct ListRunsHandler {
    registry: RunRegistry,
}

impl ListRunsHandler {
    pub(crate) fn new(registry: RunRegistry) -> Self {
        Self { registry }
    }

    pub fn handle(&self, _query: ListRunsQuery) -> Vec<RunView> {
        self.registry
            .read(|tx| tx.list().iter().map(RunView::from).collect())
    }
}
