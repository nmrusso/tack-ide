use serde::Deserialize;

/// One full sample now, outside any watch: every session, terminal and the app. CPU compares
/// with the last sample a watcher took (none: `null`); it does not move the watchers' baseline.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResourceUsageQuery {}
