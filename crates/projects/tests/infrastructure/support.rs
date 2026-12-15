//! Where the infrastructure tests keep their database (never the real data dir).

use std::path::PathBuf;

use storage::Database;
use test_support::ScratchDir;

/// The folder of the database in `scratch`, beside the project folders a test makes there.
pub fn data_dir(scratch: &ScratchDir) -> PathBuf {
    scratch.path().join("data")
}

/// A startup that failed: nothing can be read or saved.
pub fn failed_database() -> Database {
    Database::unavailable("no data directory")
}
