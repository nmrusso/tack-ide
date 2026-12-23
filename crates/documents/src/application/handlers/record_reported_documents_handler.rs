use std::path::PathBuf;
use std::sync::Arc;

use providers::{ClaudeHook, ClaudeHookEvent, ClaudeSubagent, CodexNotification, ProviderActivity};
use sessions::SessionId;

use crate::application::commands::record_reported_documents_command::RecordReportedDocumentsCommand;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::services::document_records::DocumentRecords;
use crate::application::services::file_finder::FileFinder;
use crate::domain::services::mentioned_paths::mentioned_paths;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_origin::DocumentOrigin;
use crate::domain::types::found_document::FoundDocument;

/// Records the documents in what a CLI reported: the file a Claude tool wrote, and the ones that
/// the last answer of the agent, of one of its subagents or of Codex names. A subagent's belong
/// to its session. Only files that are there count.
///
/// Blocking (the disk and the database).
#[derive(Clone)]
pub struct RecordReportedDocumentsHandler {
    records: DocumentRecords,
    sessions: Arc<dyn DocumentSessions>,
    finder: FileFinder,
}

/// What a report tells about files, and where its paths start.
struct Report {
    paths: Vec<String>,
    origin: DocumentOrigin,
    subagent: Option<ClaudeSubagent>,
    cwd: Option<PathBuf>,
}

impl RecordReportedDocumentsHandler {
    pub(crate) fn new(
        records: DocumentRecords,
        sessions: Arc<dyn DocumentSessions>,
        finder: FileFinder,
    ) -> Self {
        Self {
            records,
            sessions,
            finder,
        }
    }

    pub fn handle(&self, command: RecordReportedDocumentsCommand) -> Result<(), DocumentError> {
        let reported = command.activity;
        let Some(report) = report_of(reported.activity) else {
            return Ok(());
        };
        let Some(session) = self.sessions.find(reported.session_id) else {
            return Ok(());
        };
        let folders = self.folders(reported.session_id, &report, &session.folders);
        let mut found: Vec<FoundDocument> = Vec::new();
        for path in &report.paths {
            if let Some((path, kind)) = self.finder.document(path, &folders)
                && !found.iter().any(|known| known.path == path)
            {
                found.push(FoundDocument {
                    path,
                    kind,
                    origin: report.origin,
                });
            }
        }
        self.records
            .record(reported.session_id, session.project_id, found, reported.at)
    }

    /// Where a relative path of `report` may start: the worktree of the subagent that wrote it,
    /// the folder the report came from, then the session's.
    fn folders(
        &self,
        session_id: SessionId,
        report: &Report,
        of_session: &[PathBuf],
    ) -> Vec<PathBuf> {
        let subagent = report.subagent.as_ref().and_then(|subagent| {
            self.sessions
                .subagent_folder(session_id, &subagent.agent_id)
        });
        let mut folders = Vec::new();
        for folder in subagent
            .into_iter()
            .chain(report.cwd.clone())
            .chain(of_session.iter().cloned())
        {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        folders
    }
}

/// `None` when nothing in `activity` can name a document.
fn report_of(activity: ProviderActivity) -> Option<Report> {
    let report = match activity {
        ProviderActivity::Claude(event) => claude_report(event)?,
        ProviderActivity::Codex(event) => {
            let CodexNotification::AgentTurnComplete {
                last_assistant_message: Some(answer),
            } = event.notification
            else {
                return None;
            };
            named(&answer, None, event.cwd)
        }
        ProviderActivity::HookRequestClosed { .. } => return None,
    };
    (!report.paths.is_empty()).then_some(report)
}

fn claude_report(event: ClaudeHookEvent) -> Option<Report> {
    match event.hook {
        ClaudeHook::PostToolUse { tool, .. } => Some(Report {
            paths: vec![tool.written_file()?.to_str()?.to_owned()],
            origin: DocumentOrigin::Written,
            subagent: tool.subagent,
            cwd: event.cwd,
        }),
        ClaudeHook::Stop {
            last_assistant_message: Some(answer),
        } => Some(named(&answer, None, event.cwd)),
        // Claude compacts a conversation with an agent of no type: its summary names files
        // nobody is being shown.
        ClaudeHook::SubagentStop {
            subagent,
            last_assistant_message: Some(answer),
            ..
        } if subagent
            .agent_type
            .as_ref()
            .is_some_and(|agent_type| !agent_type.trim().is_empty()) =>
        {
            Some(named(&answer, Some(subagent), event.cwd))
        }
        _ => None,
    }
}

fn named(answer: &str, subagent: Option<ClaudeSubagent>, cwd: Option<PathBuf>) -> Report {
    Report {
        paths: mentioned_paths(answer),
        origin: DocumentOrigin::Named,
        subagent,
        cwd,
    }
}
