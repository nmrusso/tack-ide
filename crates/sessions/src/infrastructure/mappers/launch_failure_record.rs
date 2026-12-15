use std::path::PathBuf;

use providers::ProviderKind;
use serde::{Deserialize, Serialize};

use crate::domain::types::launch_failure::LaunchFailure;
use crate::infrastructure::mappers::non_utf8_path::NonUtf8Path;

/// A `LaunchFailure` as stored in `failure_message`: `{"kind":"cwdMissing","path":"/gone"}`,
/// `{"kind":"providerNotInstalled","provider":"codex"}` or
/// `{"kind":"spawnFailed","reason":"…"}`. Builds before it saved an English message instead,
/// read as `spawnFailed` with that text.
#[derive(Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum LaunchFailureRecord {
    CwdMissing {
        #[serde(default)]
        path: String,
    },
    ProviderNotInstalled {
        provider: String,
    },
    SpawnFailed {
        #[serde(default)]
        reason: String,
    },
}

impl LaunchFailureRecord {
    /// Refused when the missing folder is not UTF-8 (it would be stored as another one).
    pub(crate) fn of(failure: &LaunchFailure) -> Result<Self, NonUtf8Path> {
        Ok(match failure {
            LaunchFailure::CwdMissing { path } => Self::CwdMissing {
                path: NonUtf8Path::text_of(path)?.to_owned(),
            },
            LaunchFailure::ProviderNotInstalled { provider } => Self::ProviderNotInstalled {
                provider: provider.as_str().to_owned(),
            },
            LaunchFailure::SpawnFailed { reason } => Self::SpawnFailed {
                reason: reason.clone(),
            },
        })
    }

    /// As stored. Cannot fail: plain strings.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The failure `saved` holds; an older build's message (or anything unreadable) is
    /// `SpawnFailed` with that text.
    pub(crate) fn read(saved: &str) -> LaunchFailure {
        let record = serde_json::from_str::<Self>(saved).ok();
        match record {
            Some(Self::CwdMissing { path }) => LaunchFailure::CwdMissing {
                path: PathBuf::from(path),
            },
            Some(Self::ProviderNotInstalled { provider }) => match provider.parse::<ProviderKind>()
            {
                Ok(provider) => LaunchFailure::ProviderNotInstalled { provider },
                Err(_) => LaunchFailure::spawn_failed(saved),
            },
            Some(Self::SpawnFailed { reason }) => LaunchFailure::spawn_failed(reason),
            None => LaunchFailure::spawn_failed(saved),
        }
    }
}
