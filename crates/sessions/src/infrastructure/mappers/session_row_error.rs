use std::num::TryFromIntError;

use providers::{ProviderError, ProviderKind};
use shared::SharedError;
use thiserror::Error;

use crate::domain::types::session_error::SessionError;

/// Why a `sessions` or `session_sets` row (or its launch options) cannot be what it saves
/// (written by a newer app, or edited by hand): the row is skipped, or its options read as the
/// provider's defaults, this said in the log. Each keeps the failure behind it.
#[derive(Debug, Error)]
pub(crate) enum SessionRowError {
    #[error("the provider is unknown")]
    Provider(#[source] ProviderError),
    #[error("the {column} column is not a valid id")]
    Id {
        column: &'static str,
        source: SharedError,
    },
    #[error("the tab order {value} is out of range")]
    TabOrder { value: i64, source: TryFromIntError },
    #[error("the name is not valid")]
    Name(#[source] SessionError),
    #[error("the kind of set is unknown: {0}")]
    SetKind(String),
    #[error("the entries are not readable JSON")]
    Entries(#[source] serde_json::Error),
    #[error("entries version {found} is newer than this app's ({supported})")]
    NewerEntries { found: u32, supported: u32 },
    #[error("the launch options are not readable JSON")]
    LaunchOptions(#[source] serde_json::Error),
    #[error("launch options version {found} is newer than this app's ({supported})")]
    NewerLaunchOptions { found: u32, supported: u32 },
    #[error("the launch options are {found}'s, not {expected}'s")]
    LaunchOptionsOfAnotherProvider {
        found: ProviderKind,
        expected: ProviderKind,
    },
    #[error("the launch options are not valid")]
    InvalidLaunchOptions(#[source] ProviderError),
}
