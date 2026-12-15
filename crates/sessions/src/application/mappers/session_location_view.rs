use serde::Serialize;

use crate::application::mappers::location_source_view::LocationSourceView;

/// Where a session's agent works now, and why.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionLocationView {
    /// The folder its CLI's main agent last reported working in (a worktree it moved to), else
    /// the one it was launched in.
    pub cwd: String,
    /// The branch checked out there; `null` outside git or with a detached `HEAD`.
    pub branch: Option<String>,
    /// What placed it there: its launch, the app bringing it back, or its own agent.
    pub source: LocationSourceView,
    /// When it was placed there (milliseconds since the epoch).
    pub since: f64,
}
