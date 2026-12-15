use std::sync::Arc;

use crate::application::commands::unwatch_resource_usage_command::UnwatchResourceUsageCommand;
use crate::application::services::usage_sampler::UsageSampler;
use crate::application::services::usage_watch::UsageWatch;
use crate::domain::types::sample_detail::SampleDetail;

/// Stops sampling at a detail; with nobody left watching, sampling stops and the next sample
/// starts without a CPU baseline. Cheap.
#[derive(Clone)]
pub struct UnwatchResourceUsageHandler {
    watch: Arc<UsageWatch>,
    sampler: Arc<UsageSampler>,
}

impl UnwatchResourceUsageHandler {
    pub(crate) fn new(watch: Arc<UsageWatch>, sampler: Arc<UsageSampler>) -> Self {
        Self { watch, sampler }
    }

    pub fn handle(&self, command: UnwatchResourceUsageCommand) {
        self.watch.unwatch(SampleDetail::from(command.detail));
        if !self.watch.is_watched() {
            self.sampler.forget_baseline();
        }
    }
}
