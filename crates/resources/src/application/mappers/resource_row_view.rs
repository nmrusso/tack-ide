use serde::Serialize;

use crate::application::mappers::process_usage_view::ProcessUsageView;
use crate::application::mappers::resource_row_kind_view::ResourceRowKindView;
use crate::domain::types::usage_owner::UsageOwner;
use crate::domain::types::usage_row::UsageRow;

/// One row of the popover: a session (its CLI and everything it started), a terminal no
/// session runs in, or the app itself. `name` is the session's (a terminal's: its session's,
/// when open; the app's: empty, the UI names it); CPU is a share of the whole machine (0–100,
/// `null` until there is an earlier sample); memory is PSS (RSS where unreadable) in bytes.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRowView {
    pub kind: ResourceRowKindView,
    #[specta(optional)]
    pub session_id: Option<String>,
    #[specta(optional)]
    pub terminal_id: Option<String>,
    pub name: String,
    /// `claude` / `codex` for a session.
    #[specta(optional)]
    pub provider: Option<String>,
    #[specta(optional)]
    pub project_name: Option<String>,
    pub cpu_percent: Option<f64>,
    /// Bytes (far below 2^53: a plain number).
    #[specta(type = specta_typescript::Number)]
    pub memory_bytes: u64,
    pub process_count: u32,
    /// Its busiest processes (more CPU, then more memory), at most 3.
    pub top: Vec<ProcessUsageView>,
}

impl From<&UsageRow> for ResourceRowView {
    fn from(row: &UsageRow) -> Self {
        let (kind, session_id, terminal_id, name, provider, project_name) = match &row.owner {
            UsageOwner::Session {
                session_id,
                name,
                provider,
                project_name,
            } => (
                ResourceRowKindView::Session,
                Some(session_id.clone()),
                None,
                name.clone(),
                Some(provider.clone()),
                project_name.clone(),
            ),
            UsageOwner::Terminal {
                terminal_id,
                session_id,
                session_name,
            } => (
                ResourceRowKindView::Terminal,
                Some(session_id.clone()),
                Some(terminal_id.clone()),
                session_name.clone().unwrap_or_default(),
                None,
                None,
            ),
            UsageOwner::App => (
                ResourceRowKindView::App,
                None,
                None,
                String::new(),
                None,
                None,
            ),
        };
        Self {
            kind,
            session_id,
            terminal_id,
            name,
            provider,
            project_name,
            cpu_percent: row.cpu_percent,
            memory_bytes: row.memory_bytes,
            process_count: row.process_count,
            top: row.top.iter().map(ProcessUsageView::from).collect(),
        }
    }
}
