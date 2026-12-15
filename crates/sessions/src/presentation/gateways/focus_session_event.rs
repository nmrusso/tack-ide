use serde::Serialize;

/// The user clicked the OS notification of a session: the UI activates it (`focus-session`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "focus-session")]
pub struct FocusSessionEvent {
    pub session_id: String,
}
