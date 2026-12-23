use std::path::PathBuf;

use projects::ProjectId;
use providers::ProviderKind;
use serde::{Deserialize, Serialize};
use shared::Timestamp;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::model::session_name::SessionName;
use crate::domain::model::session_set::{SessionSet, SessionSetId};
use crate::domain::model::session_set_entry::SessionSetEntry;
use crate::domain::model::session_set_name::SessionSetName;
use crate::domain::types::session_set_kind::SessionSetKind;
use crate::domain::types::session_set_snapshot::SessionSetSnapshot;
use crate::infrastructure::mappers::launch_options_record::{
    LaunchOptionsRecord, saved_launch_options,
};
use crate::infrastructure::mappers::non_utf8_path::NonUtf8Path;
use crate::infrastructure::mappers::session_row_error::SessionRowError;
use shared::SessionId;

/// The shape of `entries` this app writes; it reads it and every older one. (The options of an
/// entry are a `LaunchOptionsRecord`, versioned on their own.)
const ENTRIES_VERSION: u32 = 1;

/// A `session_sets` row (TECHNICAL.md §6): ids are UUID text, timestamps milliseconds, `layout`
/// the UI's JSON as given, `entries` versioned JSON (`EntriesRecord`). Paths are stored as
/// text: one that is not UTF-8 is refused (`NonUtf8Path`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionSetRow {
    pub(crate) id: String,
    pub(crate) project_id: String,
    pub(crate) kind: String,
    pub(crate) name: String,
    pub(crate) entries: String,
    pub(crate) layout: String,
    pub(crate) created_at: i64,
    pub(crate) updated_at: i64,
}

/// `entries`: `{"schema_version": 1, "entries": [...]}`.
#[derive(Debug, Serialize, Deserialize)]
struct EntriesRecord {
    schema_version: u32,
    #[serde(default)]
    entries: Vec<EntryRecord>,
}

/// One entry. Read tolerantly: missing optional fields are `null`; options that can no longer
/// be used fall back to the provider's defaults (read apart, so they never make the entry
/// unreadable); an unreadable session name or id is dropped.
#[derive(Debug, Serialize, Deserialize)]
struct EntryRecord {
    #[serde(default)]
    name: Option<String>,
    provider: String,
    /// A `LaunchOptionsRecord` (older builds: the same fields without `version`).
    #[serde(default)]
    launch_options: Option<serde_json::Value>,
    cwd: String,
    #[serde(default)]
    worktree: Option<String>,
    #[serde(default)]
    conversation_id: Option<String>,
    /// `false` in what an older app saved.
    #[serde(default)]
    conversation_seen: bool,
    layout_slot: String,
    #[serde(default)]
    session_id: Option<String>,
}

impl SessionSetRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            project_id: row.try_get("project_id")?,
            kind: row.try_get("kind")?,
            name: row.try_get("name")?,
            entries: row.try_get("entries")?,
            layout: row.try_get("layout")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }

    /// The set it holds; `Err` with the reason when the row cannot be one (it is skipped).
    pub(crate) fn into_set(self) -> Result<SessionSet, SessionRowError> {
        let record: EntriesRecord =
            serde_json::from_str(&self.entries).map_err(SessionRowError::Entries)?;
        if record.schema_version > ENTRIES_VERSION {
            return Err(SessionRowError::NewerEntries {
                found: record.schema_version,
                supported: ENTRIES_VERSION,
            });
        }
        let entries = record
            .entries
            .into_iter()
            .map(EntryRecord::into_entry)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SessionSet::from_saved(SessionSetSnapshot {
            id: SessionSetId::parse(&self.id).map_err(|source| SessionRowError::Id {
                column: "id",
                source,
            })?,
            project_id: ProjectId::parse(&self.project_id).map_err(|source| {
                SessionRowError::Id {
                    column: "project_id",
                    source,
                }
            })?,
            kind: SessionSetKind::from_saved(&self.kind)
                .ok_or(SessionRowError::SetKind(self.kind))?,
            name: SessionSetName::new(&self.name).map_err(SessionRowError::Name)?,
            entries,
            layout: self.layout,
            created_at: Timestamp::from_millis(self.created_at),
            updated_at: Timestamp::from_millis(self.updated_at),
        }))
    }
}

impl EntryRecord {
    fn into_entry(self) -> Result<SessionSetEntry, SessionRowError> {
        let provider = self
            .provider
            .parse::<ProviderKind>()
            .map_err(SessionRowError::Provider)?;
        Ok(SessionSetEntry {
            name: self
                .name
                .as_deref()
                .and_then(|name| SessionName::new(name).ok()),
            provider,
            launch_options: saved_launch_options(
                self.launch_options.map(serde_json::from_value),
                provider,
            ),
            cwd: PathBuf::from(self.cwd),
            worktree: self.worktree.map(PathBuf::from),
            conversation_id: self.conversation_id.map(ProviderSessionId::existing),
            conversation_seen: self.conversation_seen,
            layout_slot: self.layout_slot,
            session_id: self
                .session_id
                .as_deref()
                .and_then(|id| SessionId::parse(id).ok()),
        })
    }

    fn of(entry: &SessionSetEntry) -> Result<Self, NonUtf8Path> {
        Ok(Self {
            name: entry.name.as_ref().map(|name| name.as_str().to_owned()),
            provider: entry.provider.as_str().to_owned(),
            // Plain strings, booleans and unit variants: cannot fail.
            launch_options: serde_json::to_value(LaunchOptionsRecord::of(&entry.launch_options))
                .ok(),
            cwd: NonUtf8Path::text_of(&entry.cwd)?.to_owned(),
            worktree: entry
                .worktree
                .as_deref()
                .map(NonUtf8Path::text_of)
                .transpose()?
                .map(str::to_owned),
            conversation_id: entry
                .conversation_id
                .as_ref()
                .map(|id| id.as_str().to_owned()),
            conversation_seen: entry.conversation_seen,
            layout_slot: entry.layout_slot.clone(),
            session_id: entry.session_id.map(|id| id.to_string()),
        })
    }
}

impl TryFrom<&SessionSet> for SessionSetRow {
    type Error = NonUtf8Path;

    fn try_from(set: &SessionSet) -> Result<Self, Self::Error> {
        let record = EntriesRecord {
            schema_version: ENTRIES_VERSION,
            entries: set
                .entries()
                .iter()
                .map(EntryRecord::of)
                .collect::<Result<_, _>>()?,
        };
        Ok(Self {
            id: set.id().to_string(),
            project_id: set.project_id().to_string(),
            kind: set.kind().as_str().to_owned(),
            name: set.name().as_str().to_owned(),
            // Plain strings and the options' record: serializing cannot fail.
            entries: serde_json::to_string(&record).unwrap_or_default(),
            layout: set.layout().to_owned(),
            created_at: set.created_at().as_millis(),
            updated_at: set.updated_at().as_millis(),
        })
    }
}
