use providers::ProviderKindView;
use serde::Serialize;

use crate::application::mappers::restore_blocker_view::RestoreBlockerView;
use crate::application::mappers::session_status_view::SessionStatusView;
use crate::domain::model::session::Session;
use crate::domain::types::project_location::ProjectLocation;
use crate::domain::types::restore_blocker::RestoreBlocker;

/// A session the previous run left open, as the restore dialog lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestorableSessionView {
    pub id: String,
    /// `null` (or absent) when the user gave it none.
    #[specta(optional)]
    pub name: Option<String>,
    pub provider: ProviderKindView,
    pub project_id: String,
    /// The project's folder name.
    pub project_name: String,
    /// The project's root folder (absolute).
    pub project_root: String,
    /// Whether its project is open now (restoring opens it otherwise).
    pub project_open: bool,
    /// Where its CLI runs.
    pub cwd: String,
    /// How the previous run left it (`interrupted`, `exited`, `failed`).
    pub status: SessionStatusView,
    /// Its last activity, in milliseconds since the Unix epoch (UTC).
    #[specta(type = specta_typescript::Number)]
    pub last_active_at: i64,
    /// Whether `restore_session` can resume it.
    pub restorable: bool,
    /// Why not, when it cannot; `null` (or absent) when it can.
    #[specta(optional)]
    pub not_restorable_reason: Option<RestoreBlockerView>,
}

impl RestorableSessionView {
    pub(crate) fn new(
        session: &Session,
        project: &ProjectLocation,
        blocker: Option<RestoreBlocker>,
    ) -> Self {
        Self {
            id: session.id().to_string(),
            name: session.name().map(|name| name.as_str().to_owned()),
            provider: session.provider().into(),
            project_id: session.project_id().to_string(),
            project_name: project.name.clone(),
            project_root: project.root.display().to_string(),
            project_open: project.is_open,
            cwd: session.cwd().display().to_string(),
            status: session.status().into(),
            last_active_at: session.last_active_at().as_millis(),
            restorable: blocker.is_none(),
            not_restorable_reason: blocker.map(RestoreBlockerView::from),
        }
    }
}
