/// A preview's page reported a mark (its picker script). `payload` is untrusted: any script of
/// the previewed page can send one. Not exposed to the app's UI (the preview's `pick` plugin
/// command sends it).
#[derive(Debug, Clone, PartialEq)]
pub struct RecordPreviewPickCommand {
    /// The preview id (from the sending webview's label, not from the page).
    pub preview_id: String,
    pub payload: serde_json::Value,
}
