use std::sync::Arc;

use crate::application::commands::watch_resource_usage_command::WatchResourceUsageCommand;
use crate::application::services::usage_watch::UsageWatch;
use crate::application::validations::watch_interval::watch_interval;
use crate::domain::types::resource_error::ResourceError;
use crate::domain::types::sample_detail::SampleDetail;

/// Starts (or re-times) sampling at a detail; the job samples at once. Cheap.
#[derive(Clone)]
pub struct WatchResourceUsageHandler {
    watch: Arc<UsageWatch>,
}

impl WatchResourceUsageHandler {
    pub(crate) fn new(watch: Arc<UsageWatch>) -> Self {
        Self { watch }
    }

    pub fn handle(&self, command: WatchResourceUsageCommand) -> Result<(), ResourceError> {
        let detail = SampleDetail::from(command.detail);
        let every = watch_interval(detail, command.interval_ms)?;
        self.watch.watch(detail, every);
        Ok(())
    }
}
