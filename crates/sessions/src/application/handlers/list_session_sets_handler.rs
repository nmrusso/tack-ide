use std::cmp::Reverse;
use std::sync::Arc;

use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::queries::list_session_sets_query::ListSessionSetsQuery;
use crate::application::validations::ids::project_id;
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;

/// A project's session sets, most recently saved first (then most recently created).
#[derive(Clone)]
pub struct ListSessionSetsHandler {
    sets: Arc<dyn SessionSetRepository>,
}

impl ListSessionSetsHandler {
    pub(crate) fn new(sets: Arc<dyn SessionSetRepository>) -> Self {
        Self { sets }
    }

    pub fn handle(&self, query: ListSessionSetsQuery) -> Result<Vec<SessionSetView>, SessionError> {
        let project_id = project_id(&query.project_id)?;
        let mut sets = self.sets.of_project(project_id)?;
        sets.retain(|set| set.belongs_to(project_id));
        sets.sort_by_key(|set| {
            (
                Reverse(set.updated_at()),
                Reverse(set.created_at()),
                set.id(),
            )
        });
        Ok(sets.iter().map(SessionSetView::from).collect())
    }
}
