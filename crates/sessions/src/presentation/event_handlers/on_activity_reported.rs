//! A session's CLI reported its activity → `ReportSessionActivity`; reports were lost (the
//! feed, or this subscriber, fell behind) → `ResyncSessionActivity`.

use shared::{EventSubscription, SharedError};

use crate::application::commands::report_session_activity_command::ReportSessionActivityCommand;
use crate::application::commands::resync_session_activity_command::ResyncSessionActivityCommand;
use crate::application::handlers::report_session_activity_handler::ReportSessionActivityHandler;
use crate::application::handlers::resync_session_activity_handler::ResyncSessionActivityHandler;
use crate::domain::types::activity_feed_item::ActivityFeedItem;

/// Runs on the blocking pool until the feed closes. Call inside the app's async runtime.
pub(crate) fn start(
    reports: EventSubscription<ActivityFeedItem>,
    report: ReportSessionActivityHandler,
    resync: ResyncSessionActivityHandler,
) -> Result<(), SharedError> {
    let resync_lagged = resync.clone();
    reports.spawn_subscriber_with_lag(
        "sessions.on-activity-reported",
        move |item| match item {
            ActivityFeedItem::Reported(reported) => {
                if let Err(error) =
                    report.handle(ReportSessionActivityCommand { report: reported })
                {
                    // E.g. a CLI of a session from another run of the app.
                    tracing::debug!(error = %shared::error_chain(&error), "activity not applied to a session");
                }
            }
            ActivityFeedItem::Lost { skipped } => resync_after_loss(&resync, skipped),
        },
        move |skipped| resync_after_loss(&resync_lagged, skipped),
    )?;
    Ok(())
}

fn resync_after_loss(resync: &ResyncSessionActivityHandler, skipped: u64) {
    if let Err(error) = resync.handle(ResyncSessionActivityCommand { skipped }) {
        tracing::warn!(error = %shared::error_chain(&error), "session activity not resynced");
    }
}
