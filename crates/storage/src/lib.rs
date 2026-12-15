//! Storage kernel of Tack IDE (TECHNICAL.md §6, §6.1): the SQLite file
//! `~/.local/share/tack-ide/state.db`, the migrations embedded from the repo-root
//! `migrations/` and the startup sequence that runs before any module is built.
//!
//! [`Database::open`] backs the file up to `state.db.bak-<from_version>` when migrations are
//! pending (the last [`BACKUPS_KEPT`] are kept), runs them (one transaction each), and refuses
//! to write to a database written by a newer app (unknown migrations). A failed migration
//! restores the backup. It never fails: the outcome is its [`StorageStatus`], and the pool is
//! only writable when the status is `Ready`.
//!
//! What the app keeps is private to the user (`private_files`): its data folder, the database, the
//! backups and every other file of its own, the ones an older build left open included
//! ([`make_app_data_private`]).
//!
//! Modules' ports are synchronous: their `Sqlite*Repository` adapters run queries through
//! [`block_on_storage`], ask a [`WriteGate`] once when built whether writes may go through, and
//! map a failed query ([`classify`] → [`StorageFailure`]) to their own errors.
//!
//! Like the shared kernel it is **not a layered module** (`crates/arch-tests` classifies it as
//! the storage kernel); unlike it, it is infrastructure: only modules' `infrastructure` and
//! `wiring` (and the composition root) use it, never a domain.

mod backups;
mod block_on_storage;
mod database;
mod database_path;
mod migrations;
mod private_files;
mod storage_error;
mod storage_failure;
mod storage_status;
mod write_gate;

pub use backups::BACKUPS_KEPT;
pub use block_on_storage::block_on_storage;
pub use database::Database;
pub use database_path::{app_data_dir_in, database_path_in, default_database_path};
pub use migrations::embedded_migrations;
pub use private_files::{
    create_own_private_dir, create_private_dir, make_app_data_private, make_files_private,
};
pub use sqlx::SqlitePool;
pub use storage_failure::{StorageFailure, classify};
pub use storage_status::StorageStatus;
pub use write_gate::WriteGate;
