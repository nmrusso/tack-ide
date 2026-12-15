use serde::Deserialize;

/// Stop a running request (its CLI is killed; it ends with a `cancelled` error). A request that
/// already ended is left alone.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CancelAssistCommand {
    pub request_id: String,
}
