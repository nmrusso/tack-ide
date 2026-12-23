use std::path::PathBuf;

use projects::ProjectId;
use providers::ProviderKind;
use shared::Timestamp;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::model::session::Session;
use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_snapshot::SessionSnapshot;
use crate::domain::types::session_status::SessionStatus;
use crate::infrastructure::mappers::launch_failure_record::LaunchFailureRecord;
use crate::infrastructure::mappers::launch_options_record::{
    LaunchOptionsRecord, saved_launch_options,
};
use crate::infrastructure::mappers::non_utf8_path::NonUtf8Path;
use crate::infrastructure::mappers::session_row_error::SessionRowError;
use shared::SessionId;

const STARTING: &str = "starting";
const RUNNING: &str = "running";
const WORKING: &str = "working";
const WAITING: &str = "waiting";
const IDLE: &str = "idle";
const EXITED: &str = "exited";
const FAILED: &str = "failed";
const INTERRUPTED: &str = "interrupted";

/// A `sessions` row (TECHNICAL.md §6): ids are UUID text, timestamps milliseconds. `status` is
/// the lifecycle as text with its detail in `exit_code` (exited) or `failure_message` (failed:
/// a `LaunchFailureRecord`). `launch_options` is a `LaunchOptionsRecord` (NULL: the provider's
/// defaults). `work_worktree` is the worktree it works in (NULL: none, or a row of an older
/// app). `conversation_seen` is 0 for a row of an older app. Paths are stored as text: one that is not UTF-8 is refused (`NonUtf8Path`).
/// What the agent was doing (`working`, `waiting`, `idle`) is saved as its state only: the
/// reason of a wait is not, since nothing runs the CLI when the row is read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionRow {
    pub(crate) id: String,
    pub(crate) project_id: String,
    pub(crate) provider: String,
    pub(crate) name: Option<String>,
    pub(crate) cwd: String,
    pub(crate) provider_session_id: Option<String>,
    pub(crate) status: String,
    pub(crate) exit_code: Option<i64>,
    pub(crate) failure_message: Option<String>,
    pub(crate) tab_order: i64,
    pub(crate) created_at: i64,
    pub(crate) last_active_at: i64,
    pub(crate) closed_at: Option<i64>,
    pub(crate) launch_options: Option<String>,
    pub(crate) work_worktree: Option<String>,
    pub(crate) conversation_seen: bool,
}

impl SessionRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            project_id: row.try_get("project_id")?,
            provider: row.try_get("provider")?,
            name: row.try_get("name")?,
            cwd: row.try_get("cwd")?,
            provider_session_id: row.try_get("provider_session_id")?,
            status: row.try_get("status")?,
            exit_code: row.try_get("exit_code")?,
            failure_message: row.try_get("failure_message")?,
            tab_order: row.try_get("tab_order")?,
            created_at: row.try_get("created_at")?,
            last_active_at: row.try_get("last_active_at")?,
            closed_at: row.try_get("closed_at")?,
            launch_options: row.try_get("launch_options")?,
            work_worktree: row.try_get("work_worktree")?,
            conversation_seen: row.try_get("conversation_seen")?,
        })
    }

    /// The session it holds, as a previous run left it (`Session::from_previous_run`); `Err`
    /// with the reason when the row cannot be one (it is skipped).
    pub(crate) fn into_session(self) -> Result<Session, SessionRowError> {
        let provider = self
            .provider
            .parse::<ProviderKind>()
            .map_err(SessionRowError::Provider)?;
        let snapshot = SessionSnapshot {
            id: SessionId::parse(&self.id).map_err(|source| SessionRowError::Id {
                column: "id",
                source,
            })?,
            project_id: ProjectId::parse(&self.project_id).map_err(|source| {
                SessionRowError::Id {
                    column: "project_id",
                    source,
                }
            })?,
            provider,
            launch_options: saved_launch_options(
                self.launch_options.as_deref().map(serde_json::from_str),
                provider,
            ),
            // A name that is no longer valid is dropped, not the session.
            name: self
                .name
                .as_deref()
                .and_then(|name| SessionName::new(name).ok()),
            cwd: PathBuf::from(self.cwd),
            provider_session_id: self.provider_session_id.map(ProviderSessionId::existing),
            conversation_seen: self.conversation_seen,
            status: status_of(&self.status, self.exit_code, self.failure_message),
            tab_order: u32::try_from(self.tab_order).map_err(|source| {
                SessionRowError::TabOrder {
                    value: self.tab_order,
                    source,
                }
            })?,
            created_at: Timestamp::from_millis(self.created_at),
            last_active_at: Timestamp::from_millis(self.last_active_at),
            closed_at: self.closed_at.map(Timestamp::from_millis),
            work_worktree: self.work_worktree.map(PathBuf::from),
        };
        Ok(Session::from_previous_run(snapshot))
    }
}

/// A status this app does not know (written by a newer one: `status` has no `CHECK` so new
/// values need no table rebuild) means nothing it can run: read as `Interrupted`, so the
/// session stays restorable.
fn status_of(
    status: &str,
    exit_code: Option<i64>,
    failure_message: Option<String>,
) -> SessionStatus {
    match status {
        STARTING => SessionStatus::Starting,
        // Its CLI was live whatever its agent did: read as running, so the previous run's
        // session comes back `Interrupted` (`Session::from_previous_run`).
        RUNNING | WORKING | WAITING | IDLE => SessionStatus::Running,
        EXITED => SessionStatus::Exited {
            code: exit_code
                .and_then(|code| u32::try_from(code).ok())
                .unwrap_or(1),
        },
        FAILED => SessionStatus::Failed {
            failure: LaunchFailureRecord::read(failure_message.as_deref().unwrap_or_default()),
        },
        INTERRUPTED => SessionStatus::Interrupted,
        unknown => {
            tracing::warn!(
                status = unknown,
                "unknown session status; read as interrupted"
            );
            SessionStatus::Interrupted
        }
    }
}

impl TryFrom<&Session> for SessionRow {
    type Error = NonUtf8Path;

    fn try_from(session: &Session) -> Result<Self, Self::Error> {
        let (status, exit_code, failure_message) = match session.status() {
            SessionStatus::Starting => (STARTING, None, None),
            SessionStatus::Running => (RUNNING, None, None),
            SessionStatus::Working => (WORKING, None, None),
            SessionStatus::Waiting { .. } => (WAITING, None, None),
            SessionStatus::Idle => (IDLE, None, None),
            SessionStatus::Exited { code } => (EXITED, Some(i64::from(*code)), None),
            SessionStatus::Failed { failure } => (
                FAILED,
                None,
                Some(LaunchFailureRecord::of(failure)?.to_json()),
            ),
            SessionStatus::Interrupted => (INTERRUPTED, None, None),
        };
        Ok(Self {
            id: session.id().to_string(),
            project_id: session.project_id().to_string(),
            provider: session.provider().as_str().to_owned(),
            name: session.name().map(|name| name.as_str().to_owned()),
            cwd: NonUtf8Path::text_of(session.cwd())?.to_owned(),
            provider_session_id: session
                .provider_session_id()
                .map(|id| id.as_str().to_owned()),
            status: status.to_owned(),
            exit_code,
            failure_message,
            tab_order: i64::from(session.tab_order()),
            created_at: session.created_at().as_millis(),
            last_active_at: session.last_active_at().as_millis(),
            closed_at: session.closed_at().map(Timestamp::as_millis),
            launch_options: Some(LaunchOptionsRecord::of(session.launch_options()).to_json()),
            work_worktree: session
                .work_worktree()
                .map(NonUtf8Path::text_of)
                .transpose()?
                .map(ToOwned::to_owned),
            conversation_seen: session.conversation_seen(),
        })
    }
}
