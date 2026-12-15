// Allowed: wiring takes the pool and builds the adapters.
use storage::SqlitePool;

pub fn build(pool: SqlitePool) -> SqlitePool {
    pool
}
