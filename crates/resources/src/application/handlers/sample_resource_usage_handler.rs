use std::sync::Arc;
use std::time::Duration;

use shared::{Clock, EventBus};

use crate::application::commands::sample_resource_usage_command::SampleResourceUsageCommand;
use crate::application::services::usage_sampler::UsageSampler;
use crate::application::services::usage_watch::UsageWatch;
use crate::domain::events::resource_usage_sampled::ResourceUsageSampled;

/// The sampling job's tick: when a sample is due for whoever watches, takes it at the detail
/// they want and publishes `ResourceUsageSampled`. Answers how long until the next one is due
/// (`None`: nobody watches). Blocking when it samples (reads `/proc`).
#[derive(Clone)]
pub struct SampleResourceUsageHandler {
    watch: Arc<UsageWatch>,
    sampler: Arc<UsageSampler>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<ResourceUsageSampled>>,
}

impl SampleResourceUsageHandler {
    pub(crate) fn new(
        watch: Arc<UsageWatch>,
        sampler: Arc<UsageSampler>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ResourceUsageSampled>>,
    ) -> Self {
        Self {
            watch,
            sampler,
            clock,
            events,
        }
    }

    pub fn handle(&self, _command: SampleResourceUsageCommand) -> Option<Duration> {
        let now = self.clock.now();
        let Some(due) = self.watch.take_due(now) else {
            return self.watch.due_in(now);
        };
        match self.sampler.sample(due.detail) {
            Ok(usage) => {
                self.watch.sampled(due, now, usage.measured_cpu());
                self.events.publish(ResourceUsageSampled { usage });
            }
            Err(error) => {
                tracing::warn!(%error, "resources not sampled");
                // Tried: the next try waits a whole interval.
                self.watch.sampled(due, now, true);
            }
        }
        self.watch.due_in(self.clock.now())
    }
}
