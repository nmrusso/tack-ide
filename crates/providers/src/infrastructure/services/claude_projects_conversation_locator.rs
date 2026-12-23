use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use shared::{ProcessEnvironment, variable_value};
use uuid::Uuid;

use crate::domain::services::claude_conversation_locator::ClaudeConversationLocator;
use crate::domain::types::conversation_presence::ConversationPresence;

/// The variable that names the user's home folder, as Claude finds it.
const HOME: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

/// `ClaudeConversationLocator` on the files Claude writes: `<projects>/<folder>/<session id>.jsonl`,
/// `<projects>` being `$CLAUDE_CONFIG_DIR/projects` (`~/.claude/projects` by default) in the
/// environment sessions start with, read at each lookup. Every project's folder is looked in:
/// Claude names them after the working folder in a way of its own. Only names are looked at, never
/// a conversation's content, and nothing is written.
///
/// `Missing` too when Claude's folder has no `<projects>` yet: it never wrote a conversation.
/// `Unknown` when Claude's folder is absent, `<projects>` cannot be listed, or one of its folders
/// cannot be looked into (a link to an unmounted disk included) while no other has the file.
pub(crate) struct ClaudeProjectsConversationLocator {
    environment: Arc<dyn ProcessEnvironment>,
}

impl ClaudeProjectsConversationLocator {
    pub(crate) fn new(environment: Arc<dyn ProcessEnvironment>) -> Self {
        Self { environment }
    }

    /// `None` when it is not known: no home, or a folder relative to wherever Claude runs.
    fn claude_dir(&self) -> Option<PathBuf> {
        let variables = self.environment.variables();
        variable_value(&variables, "CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                variable_value(&variables, HOME).map(|home| Path::new(home).join(".claude"))
            })
            .filter(|claude| claude.is_absolute())
    }
}

impl ClaudeConversationLocator for ClaudeProjectsConversationLocator {
    fn presence(&self, session_id: &str) -> ConversationPresence {
        // It becomes part of a path: nothing but a UUID does.
        let Ok(id) = Uuid::parse_str(session_id.trim()) else {
            return ConversationPresence::Unknown;
        };
        let Some(claude) = self.claude_dir() else {
            return ConversationPresence::Unknown;
        };
        look_in(&claude, &format!("{id}.jsonl")).unwrap_or_else(|error| {
            tracing::warn!(%error, claude = %claude.display(), "claude conversations cannot be looked up");
            ConversationPresence::Unknown
        })
    }
}

/// Whether a project's folder of `claude` has `file`; the error of what could not be looked at when
/// none of the others has it.
fn look_in(claude: &Path, file: &str) -> io::Result<ConversationPresence> {
    let projects = claude.join("projects");
    if fs::metadata(claude)?.is_dir() && is_absent(&projects) {
        return Ok(ConversationPresence::Missing);
    }
    let mut unreadable = None;
    for entry in fs::read_dir(projects)? {
        match entry.and_then(|entry| has_file(&entry.path(), file)) {
            Ok(true) => return Ok(ConversationPresence::Exists),
            Ok(false) => {}
            Err(error) => unreadable = Some(error),
        }
    }
    unreadable.map_or(Ok(ConversationPresence::Missing), Err)
}

/// Whether nothing has that name: a link to a folder that is gone (an unmounted disk) is there.
fn is_absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// Whether `folder` has `file`; an error when either is a link to something that is gone.
fn has_file(folder: &Path, file: &str) -> io::Result<bool> {
    if !fs::metadata(folder)?.is_dir() {
        // A file among the projects' folders.
        return Ok(false);
    }
    let path = folder.join(file);
    if is_absent(&path) {
        return Ok(false);
    }
    Ok(fs::metadata(path)?.is_file())
}
