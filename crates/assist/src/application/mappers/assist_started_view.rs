use serde::Serialize;

/// A request that started: its id, which every `assist-progress` event of it carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistStartedView {
    pub request_id: String,
}
