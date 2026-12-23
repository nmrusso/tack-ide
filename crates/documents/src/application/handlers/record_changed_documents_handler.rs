use std::path::{Path, PathBuf};
use std::sync::Arc;

use sessions::SessionId;
use shared::Clock;

use crate::application::commands::record_changed_documents_command::RecordChangedDocumentsCommand;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::services::document_records::DocumentRecords;
use crate::application::services::file_finder::FileFinder;
use crate::application::services::followed_folders::FollowedFolders;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_kind::DocumentKind;
use crate::domain::types::document_origin::DocumentOrigin;
use crate::domain::types::found_document::FoundDocument;

/// The most documents taken from one burst of changes: more is a checkout or an unpacked
/// archive, not what an agent wrote for the user.
const MAX_IN_A_BURST: usize = 50;

/// Records the documents that changed in the folder of a Codex session while it works, and says
/// when one that it has is gone. Not what the ignore rules match, nor what is outside the folder.
///
/// Blocking (the disk and the database).
#[derive(Clone)]
pub struct RecordChangedDocumentsHandler {
    records: DocumentRecords,
    sessions: Arc<dyn DocumentSessions>,
    followed: FollowedFolders,
    finder: FileFinder,
    clock: Arc<dyn Clock>,
}

impl RecordChangedDocumentsHandler {
    pub(crate) fn new(
        records: DocumentRecords,
        sessions: Arc<dyn DocumentSessions>,
        followed: FollowedFolders,
        finder: FileFinder,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            records,
            sessions,
            followed,
            finder,
            clock,
        }
    }

    pub fn handle(&self, command: &RecordChangedDocumentsCommand) -> Result<(), DocumentError> {
        let now = self.clock.now();
        let working = self.followed.working_in(&command.root, now);
        let changed: Vec<&Path> = command
            .paths
            .iter()
            .map(PathBuf::as_path)
            .filter(|path| DocumentKind::of(path).is_some())
            .collect();
        if working.is_empty() || changed.is_empty() {
            return Ok(());
        }
        let found = self.found(&command.root, &changed);
        for session_id in working {
            let Some(session) = self.sessions.find(session_id) else {
                continue;
            };
            if found.is_empty() {
                self.tell_what_is_gone(session_id, &changed)?;
            } else {
                self.records
                    .record(session_id, session.project_id, found.clone(), now)?;
            }
        }
        Ok(())
    }

    /// The documents among `changed` that are there and are the folder's own.
    fn found(&self, root: &Path, changed: &[&Path]) -> Vec<FoundDocument> {
        if changed.len() > MAX_IN_A_BURST {
            tracing::debug!(
                changed = changed.len(),
                "too many documents changed at once"
            );
            return Vec::new();
        }
        let mut listed: Vec<(&Path, Vec<PathBuf>)> = Vec::new();
        let mut found = Vec::new();
        for path in changed {
            let Some(folder) = path.parent() else {
                continue;
            };
            if !listed.iter().any(|(known, _)| *known == folder) {
                listed.push((folder, self.followed.files_in(root, folder)));
            }
            let is_there = listed
                .iter()
                .any(|(known, files)| *known == folder && files.iter().any(|file| file == path));
            if is_there
                && let Some(text) = path.to_str()
                && let Some((path, kind)) = self.finder.document(text, &[])
                && shared::is_within(&path, root)
            {
                found.push(FoundDocument {
                    path,
                    kind,
                    origin: DocumentOrigin::Written,
                });
            }
        }
        found
    }

    fn tell_what_is_gone(
        &self,
        session_id: SessionId,
        changed: &[&Path],
    ) -> Result<(), DocumentError> {
        let gone = self.records.of_session(session_id)?.iter().any(|document| {
            changed.contains(&document.path()) && self.records.is_missing(document)
        });
        if gone {
            self.records.publish_a_change(session_id);
        }
        Ok(())
    }
}
