use std::fs;

use sqlx::sqlite::SqliteConnectOptions;

pub struct Database {
    pub options: SqliteConnectOptions,
}

impl Database {
    pub fn exists(path: &std::path::Path) -> bool {
        fs::metadata(path).is_ok()
    }
}
