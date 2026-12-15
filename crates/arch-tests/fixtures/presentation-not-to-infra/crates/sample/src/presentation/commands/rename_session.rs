// Offender: a Tauri command building the adapter itself (only wiring knows implementations).
use crate::infrastructure::repositories::{sqlite_session_repository::SqliteSessionRepository};

pub fn rename_session() {
    let _ = SqliteSessionRepository;
}
