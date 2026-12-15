use storage::{StorageFailure, classify};
use thiserror::Error;

use crate::domain::model::session_set::SessionSetId;
use crate::domain::types::session_error::SessionError;
use crate::infrastructure::mappers::non_utf8_path::NonUtf8Path;
use shared::FailureCause;
use shared::SessionId;

/// What the sessions' `Sqlite*` repositories fail with, each with the database's error (or what
/// could not be written as a row). Mapped
/// once, at the repository port, to `SessionError` (`StorageReadOnly` when the database only
/// accepts reads; `Storage` otherwise, the cause kept).
#[derive(Debug, Error)]
pub(crate) enum SessionStorageError {
    #[error("cannot save session {id}")]
    SaveSession { id: SessionId, source: sqlx::Error },
    #[error("cannot save session {id}")]
    UnstorableSession { id: SessionId, source: NonUtf8Path },
    #[error("cannot read the session sets")]
    ReadSets { source: sqlx::Error },
    #[error("cannot save session set {id}")]
    SaveSet {
        id: SessionSetId,
        source: sqlx::Error,
    },
    #[error("cannot save session set {id}")]
    UnstorableSet {
        id: SessionSetId,
        source: NonUtf8Path,
    },
    #[error("cannot delete session set {id}")]
    DeleteSet {
        id: SessionSetId,
        source: sqlx::Error,
    },
}

impl SessionStorageError {
    /// The database's error, when the database failed.
    fn query_error(&self) -> Option<&sqlx::Error> {
        match self {
            Self::SaveSession { source, .. }
            | Self::ReadSets { source }
            | Self::SaveSet { source, .. }
            | Self::DeleteSet { source, .. } => Some(source),
            Self::UnstorableSession { .. } | Self::UnstorableSet { .. } => None,
        }
    }
}

/// Logged at error level unless the database only accepts reads (expected: the write changes
/// nothing).
impl From<SessionStorageError> for SessionError {
    fn from(error: SessionStorageError) -> Self {
        if error
            .query_error()
            .is_some_and(|query| classify(query).is_read_only())
        {
            return Self::StorageReadOnly;
        }
        tracing::error!(error = %shared::error_chain(&error), "sessions storage failed");
        Self::Storage(FailureCause::new(error))
    }
}

/// A write the gate refused before it reached the database (`WriteGate::ensure`).
impl From<StorageFailure> for SessionError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(FailureCause::new(failure)),
        }
    }
}
