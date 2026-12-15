// Offender: the storage kernel named by a qualified path, not a `use`.
pub(crate) fn writable(database: &storage::Database) -> bool {
    database.is_writable()
}
