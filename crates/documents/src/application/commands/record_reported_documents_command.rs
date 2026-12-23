use providers::ActivityReported;

/// Record the documents in what a session's CLI reported: the file a tool wrote, the ones an
/// answer names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordReportedDocumentsCommand {
    pub activity: ActivityReported,
}
