use serde::Deserialize;

/// Show an entry in the desktop file manager.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RevealInSystemCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The entry: absolute, or relative to the root.
    pub path: String,
}
