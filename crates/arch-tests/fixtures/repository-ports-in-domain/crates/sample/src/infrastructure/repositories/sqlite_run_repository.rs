use crate::application::ports::run_repository::RunRepository;

// Offender: its trait is not a domain repository.
pub struct SqliteRunRepository;

impl RunRepository for SqliteRunRepository {
    fn save(&self) {}
}
