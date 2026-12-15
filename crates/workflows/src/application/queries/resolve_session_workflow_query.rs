use serde::Deserialize;

/// The workflow of a session's location: its profile (if any), branch and ticket.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResolveSessionWorkflowQuery {
    /// Absolute path of the working tree the session is in.
    pub root: String,
    /// The session's branch; the one checked out at `root` when absent.
    pub branch: Option<String>,
    /// For `{session_name}` in artifact paths.
    pub session_name: Option<String>,
    /// The feature folder picked (the Artifacts header's picker); the profile's rule decides
    /// when absent.
    #[serde(default)]
    #[specta(optional)]
    pub feature: Option<String>,
    /// The ticket picked (the Artifacts header's picker, one of `ticketCandidates`); detected
    /// from the branch, else from the ticket folders it changed, when absent or gone.
    #[serde(default)]
    #[specta(optional)]
    pub ticket: Option<String>,
}
