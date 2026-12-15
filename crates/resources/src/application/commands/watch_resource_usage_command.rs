use serde::Deserialize;

use crate::application::mappers::resource_detail_view::ResourceDetailView;

/// Someone watches the app's resources: the button's background total (`totals`, every
/// `intervalMs` from the setting) or the popover (`full`, every couple of seconds while it is
/// open). Samples arrive as `resource-usage-changed`, the first at once. Watching the same
/// detail again replaces its interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchResourceUsageCommand {
    pub detail: ResourceDetailView,
    /// `full`: 500 ms to 1 minute; `totals`: 1 s to 1 hour.
    pub interval_ms: u32,
}
