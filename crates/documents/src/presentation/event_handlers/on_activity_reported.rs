//! `ActivityReported` (the Provider module) → `RecordReportedDocuments`, on the blocking pool (it
//! asks the disk and the database). Reports lost (this subscriber fell behind) are logged: a
//! document they named is listed when it is named again.

use providers::ActivityReported;
use shared::{EventSubscription, SharedError};

use crate::application::commands::record_reported_documents_command::RecordReportedDocumentsCommand;
use crate::application::handlers::record_reported_documents_handler::RecordReportedDocumentsHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    activity: EventSubscription<ActivityReported>,
    record: RecordReportedDocumentsHandler,
) -> Result<(), SharedError> {
    activity.spawn_subscriber("documents.on_activity_reported", move |activity| {
        let session_id = activity.session_id;
        if let Err(error) = record.handle(RecordReportedDocumentsCommand { activity }) {
            tracing::warn!(%error, %session_id, "the documents of a report were not recorded");
        }
    })?;
    Ok(())
}
