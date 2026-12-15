use std::sync::Arc;

use crate::application::mappers::resource_usage_view::ResourceUsageView;
use crate::application::queries::resource_usage_query::ResourceUsageQuery;
use crate::application::services::usage_sampler::UsageSampler;
use crate::domain::types::resource_error::ResourceError;
use crate::domain::types::sample_detail::SampleDetail;

/// A full sample now, without moving the watchers' baseline. Blocking (reads `/proc`).
#[derive(Clone)]
pub struct ResourceUsageHandler {
    sampler: Arc<UsageSampler>,
}

impl ResourceUsageHandler {
    pub(crate) fn new(sampler: Arc<UsageSampler>) -> Self {
        Self { sampler }
    }

    pub fn handle(&self, _query: ResourceUsageQuery) -> Result<ResourceUsageView, ResourceError> {
        let usage = self.sampler.peek(SampleDetail::Full)?;
        Ok(ResourceUsageView::from(&usage))
    }
}
