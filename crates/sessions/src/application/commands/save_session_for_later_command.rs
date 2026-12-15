use serde::Deserialize;

/// Put one open session away ("save for later"): kept under its own name as a set of kind
/// `single`, then closed. The project's other sessions are not touched.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveSessionForLaterCommand {
    pub session_id: String,
}
