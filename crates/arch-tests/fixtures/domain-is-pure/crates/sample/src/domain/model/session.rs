// Offender: a domain entity reaching for the database.
use sqlx::SqlitePool;
// Offender: the storage kernel is infrastructure (it wraps the SQLite pool).
use storage::Database;
// Offender: the process kernel is infrastructure (it starts processes).
use process::BoundedCommand;

pub struct Session {
    pub pool: SqlitePool,
    pub database: Database,
    pub probe: BoundedCommand,
}
