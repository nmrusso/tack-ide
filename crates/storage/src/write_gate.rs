use sqlx::SqlitePool;

use crate::block_on_storage::block_on_storage;
use crate::storage_failure::StorageFailure;

/// Whether a repository may write: asked once, when the repository is built, so a database that
/// only accepts reads (newer than the app, or a failed startup) refuses every save up front and
/// nothing changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteGate {
    open: bool,
}

impl WriteGate {
    /// Asks `pool` whether it accepts writes. Blocking (through [`block_on_storage`]). A pool
    /// that cannot even be asked is treated as read-only.
    pub fn probe(pool: &SqlitePool) -> Self {
        Self {
            open: block_on_storage(accepts_writes(pool.clone())),
        }
    }

    /// A gate that refuses every write (for example, the rows could not be loaded, so a save
    /// could overwrite what this run never read).
    pub fn closed() -> Self {
        Self { open: false }
    }

    pub fn accepts_writes(self) -> bool {
        self.open
    }

    /// `Ok` when writes may go through; [`StorageFailure::ReadOnly`] otherwise.
    ///
    /// # Errors
    ///
    /// [`StorageFailure::ReadOnly`] when the database only accepts reads.
    pub fn ensure(self) -> Result<(), StorageFailure> {
        if self.open {
            Ok(())
        } else {
            Err(StorageFailure::ReadOnly)
        }
    }
}

/// `false` when the startup left `pool` read-only or when it cannot even be asked.
async fn accepts_writes(pool: SqlitePool) -> bool {
    match sqlx::query_scalar::<_, i64>("PRAGMA query_only")
        .fetch_one(&pool)
        .await
    {
        Ok(query_only) => query_only == 0,
        Err(error) => {
            tracing::warn!(%error, "cannot tell whether the database accepts writes");
            false
        }
    }
}
