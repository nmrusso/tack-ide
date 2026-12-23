//! `FilesChanged` (the Files module) → `RecordChangedDocuments`, on the blocking pool.

use files::FilesChanged;
use shared::{EventSubscription, SharedError};

use crate::application::commands::record_changed_documents_command::RecordChangedDocumentsCommand;
use crate::application::handlers::record_changed_documents_handler::RecordChangedDocumentsHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    changes: EventSubscription<FilesChanged>,
    record: RecordChangedDocumentsHandler,
) -> Result<(), SharedError> {
    changes.spawn_subscriber("documents.on_files_changed", move |change| {
        let command = RecordChangedDocumentsCommand {
            root: change.root.as_path().to_path_buf(),
            paths: change.paths,
        };
        if let Err(error) = record.handle(&command) {
            tracing::warn!(%error, "changed documents were not recorded");
        }
    })?;
    Ok(())
}
