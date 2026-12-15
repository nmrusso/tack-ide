use serde::Serialize;

use crate::application::mappers::resource_usage_view::ResourceUsageView;
use crate::domain::events::resource_usage_sampled::ResourceUsageSampled;

/// A sample for whoever watches (`resource-usage-changed`): `{ usage }`, a `totals` sample for
/// the button or a `full` one for the popover.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "resource-usage-changed")]
pub struct ResourceUsageChangedEvent {
    pub usage: ResourceUsageView,
}

impl From<&ResourceUsageSampled> for ResourceUsageChangedEvent {
    fn from(event: &ResourceUsageSampled) -> Self {
        Self {
            usage: ResourceUsageView::from(&event.usage),
        }
    }
}
