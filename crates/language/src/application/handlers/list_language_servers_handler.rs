use std::sync::Arc;

use crate::application::mappers::language_server_view::LanguageServerView;
use crate::application::queries::list_language_servers_query::ListLanguageServersQuery;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;

/// The live servers, oldest first.
pub struct ListLanguageServersHandler {
    repository: Arc<dyn LanguageServerRepository>,
}

impl ListLanguageServersHandler {
    pub(crate) fn new(repository: Arc<dyn LanguageServerRepository>) -> Self {
        Self { repository }
    }

    pub fn handle(&self, _query: ListLanguageServersQuery) -> Vec<LanguageServerView> {
        self.repository
            .all()
            .iter()
            .map(LanguageServerView::from)
            .collect()
    }
}
