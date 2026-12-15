use crate::domain::types::stall_thresholds::StallThresholds;

/// Port: the stall thresholds as the user set them (Settings → General), read on every report
/// and every stall check, so a change applies at once.
pub trait StallThresholdsSource: Send + Sync {
    fn current(&self) -> StallThresholds;
}
