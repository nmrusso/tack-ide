use std::sync::Arc;

use crate::application::handlers::rename_session_handler::RenameSessionHandler;
use crate::infrastructure::repositories::sqlite_session_repository::SqliteSessionRepository;

pub struct Handlers {
    pub(crate) rename_session: RenameSessionHandler,
}

pub fn build() -> Handlers {
    let repository = Arc::new(SqliteSessionRepository);
    Handlers { rename_session: RenameSessionHandler::new(repository) }
}

/// Wiring may take the storage kernel's pool (only it and infrastructure may).
pub fn build_with(pool: storage::SqlitePool) -> (Handlers, storage::SqlitePool) {
    (build(), pool)
}

/// A `test-support` feature gate is not an inline test: other crates' tests use these doubles.
#[cfg(any(test, feature = "test-support"))]
pub fn in_memory() -> Handlers {
    build()
}

/// Wiring may hand another module's handlers to a `module_*` adapter.
pub fn build_on(other: other::wiring::OtherHandlers) -> (Handlers, other::wiring::OtherHandlers) {
    (build(), other)
}
