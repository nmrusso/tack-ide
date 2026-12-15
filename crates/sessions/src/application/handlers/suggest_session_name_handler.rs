use providers::ProviderKind;

use crate::application::queries::suggest_session_name_query::SuggestSessionNameQuery;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::project_id;
use crate::domain::types::session_error::SessionError;

/// The default name a session created now without one would get ("Claude 2"), to show before it is
/// created. Nothing is held: another session may take it meanwhile, and a session created
/// without a name then gets the next free one.
///
/// Blocking (waits for a change under way to be saved): async entry points run it on a blocking
/// thread.
#[derive(Clone)]
pub struct SuggestSessionNameHandler {
    changes: SessionChanges,
}

impl SuggestSessionNameHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, query: &SuggestSessionNameQuery) -> Result<String, SessionError> {
        let project_id = project_id(&query.project_id)?;
        let _naming = self.changes.lock();
        let name = self
            .changes
            .default_name(project_id, ProviderKind::from(query.provider));
        Ok(name.to_string())
    }
}
