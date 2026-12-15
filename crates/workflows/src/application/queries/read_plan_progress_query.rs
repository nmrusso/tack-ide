use serde::Deserialize;

/// The progress of the plan of a session's location, for the badge next to the session.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadPlanProgressQuery {
    pub root: String,
    pub branch: Option<String>,
    pub session_name: Option<String>,
}
