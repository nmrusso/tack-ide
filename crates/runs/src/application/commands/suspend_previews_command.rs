use serde::Deserialize;

/// Hide every preview while an overlay of the app is open (menus, dialogs, the palette,
/// toasts, drag and drop: the native views are drawn above the app), and show the visible ones
/// again after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SuspendPreviewsCommand {
    pub suspended: bool,
}
