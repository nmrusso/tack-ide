use crate::domain::model::session::Session;

// Offender: a repository implementing no domain trait (application would have to name it).
pub struct SqliteSessionRepository;

impl SqliteSessionRepository {
    pub fn save(&self, _session: &Session) {}
}
