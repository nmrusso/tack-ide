// Offender: a handler calling another handler through the sublayer re-export.
pub struct ArchiveSessionHandler {
    pub rename: crate::application::handlers::RenameSessionHandler,
}
