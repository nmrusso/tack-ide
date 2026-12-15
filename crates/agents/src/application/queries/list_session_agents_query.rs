use serde::Deserialize;

use crate::application::queries::find_session_agents_query::FindSessionAgentsQuery;
use crate::application::validations::ids::session_id;
use crate::domain::types::agent_error::AgentError;

/// The subagents of a session, in the order they started.
// The UI's form of `FindSessionAgents`: the session id as text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListSessionAgentsQuery {
    pub session_id: String,
}

/// Fails with `InvalidSessionId`.
impl TryFrom<ListSessionAgentsQuery> for FindSessionAgentsQuery {
    type Error = AgentError;

    fn try_from(query: ListSessionAgentsQuery) -> Result<Self, Self::Error> {
        Ok(Self {
            session_id: session_id(&query.session_id)?,
        })
    }
}
