use std::ops::RangeInclusive;
use std::time::Duration;

use crate::domain::types::resource_error::ResourceError;
use crate::domain::types::sample_detail::SampleDetail;

/// The interval a watcher may ask for: the popover's from half a second to a minute, the
/// background total's from a second to an hour.
pub(crate) fn watch_interval(detail: SampleDetail, millis: u32) -> Result<Duration, ResourceError> {
    let range: RangeInclusive<u32> = match detail {
        SampleDetail::Full => 500..=60_000,
        SampleDetail::Totals => 1_000..=3_600_000,
    };
    if range.contains(&millis) {
        Ok(Duration::from_millis(u64::from(millis)))
    } else {
        Err(ResourceError::InvalidInput {
            field: "intervalMs".to_owned(),
            reason: format!("must be between {} and {} ms", range.start(), range.end()),
        })
    }
}
