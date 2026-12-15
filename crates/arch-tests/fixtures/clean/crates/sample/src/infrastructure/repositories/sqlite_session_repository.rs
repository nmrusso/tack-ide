use std::fs;

use crate::domain::model::session::Session;
use crate::domain::repositories::session_repository::SessionRepository;

pub struct SqliteSessionRepository;

impl SessionRepository for SqliteSessionRepository {
    fn save(&self, _session: &Session) {
        let _ = fs::read("db");
        let _ = sqlx::query!("SELECT 1");
    }
}
