use std::time::Duration;

use settings::ReadSettingsQuery;
use settings::wiring::SettingsHandlers;

use crate::application::ports::stall_thresholds_source::StallThresholdsSource;
use crate::domain::types::stall_thresholds::StallThresholds;

/// `StallThresholdsSource` on the Settings module's contract (`ReadSettings`, shared from memory).
/// Settings that cannot be read give the built-in thresholds.
pub(crate) struct ModuleStallThresholds {
    settings: SettingsHandlers,
}

impl ModuleStallThresholds {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }
}

impl StallThresholdsSource for ModuleStallThresholds {
    fn current(&self) -> StallThresholds {
        match self.settings.read_settings.handle(ReadSettingsQuery {}) {
            Ok(settings) => StallThresholds {
                tool_after: Duration::from_secs(u64::from(settings.general.stall_tool_after_secs)),
                silent_after: Duration::from_secs(u64::from(
                    settings.general.stall_silent_after_secs,
                )),
            },
            Err(error) => {
                tracing::warn!(%error, "the settings cannot be read; default stall thresholds");
                StallThresholds::DEFAULT
            }
        }
    }
}
