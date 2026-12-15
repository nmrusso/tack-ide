use serde::Deserialize;

use crate::application::mappers::resource_detail_view::ResourceDetailView;

/// The watcher of `detail` stops (the popover closed: back to the background total, if on; the
/// setting turned off: no background sampling). Nobody left watching: no sampling at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UnwatchResourceUsageCommand {
    pub detail: ResourceDetailView,
}
