//! `ActivityReported` → `RecordRequestActivity`. Reports lost (this subscriber fell behind) are
//! only logged: stale requests leave with their turn.

use providers::ActivityReported;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::record_request_activity_command::RecordRequestActivityCommand;
use crate::application::handlers::record_request_activity_handler::RecordRequestActivityHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    activity: EventSubscription<ActivityReported>,
    record: RecordRequestActivityHandler,
) -> Result<Subscriber, SharedError> {
    activity.spawn_subscriber("inbox-on-activity-reported", move |reported| {
        record.handle(RecordRequestActivityCommand { activity: reported });
    })
}
