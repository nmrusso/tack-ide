//! Test default of the stall thresholds (feature `test-support`, never in the app).

use crate::application::ports::stall_thresholds_source::StallThresholdsSource;
use crate::domain::types::stall_thresholds::StallThresholds;

/// `StallThresholdsSource` that always answers the same thresholds.
pub(crate) struct FixedStallThresholds(pub(crate) StallThresholds);

impl StallThresholdsSource for FixedStallThresholds {
    fn current(&self) -> StallThresholds {
        self.0
    }
}
