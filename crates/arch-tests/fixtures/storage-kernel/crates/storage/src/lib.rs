//! Storage kernel: no layers (loose files, its own folders, public items in `lib.rs`) and free to
//! touch the database and the filesystem. None of the module or purity rules apply.
mod backups;
mod database;

pub use database::Database;
pub use sqlx::SqlitePool;

pub const BACKUPS_KEPT: usize = 3;

pub struct StorageStatus;
