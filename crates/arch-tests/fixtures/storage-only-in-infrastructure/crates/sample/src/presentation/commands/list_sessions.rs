// Offender: a Tauri command querying the database itself.
use storage::{SqlitePool as Pool, block_on_storage};

pub fn list_sessions(pool: &Pool) {
    let _ = block_on_storage(sqlx::query("SELECT 1").execute(pool));
}
