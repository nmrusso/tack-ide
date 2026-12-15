use std::path::PathBuf;
use std::sync::Arc;

use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::domain::events::session_work_context_changed::SessionWorkContextChanged;
use crate::domain::model::session::Session;

/// Attributes a session to a worktree of its project (TECHNICAL.md §3.5 Project, "The session
/// owns the worktree"): the worktree its main agent's folder is in (the Project module's rule,
/// through `ProjectWorktrees`); a folder outside every worktree counts for nothing. Fed only
/// with the session's own moves, never with a subagent's work.
#[derive(Clone)]
pub(crate) struct WorkAttribution {
    worktrees: Arc<dyn ProjectWorktrees>,
}

impl WorkAttribution {
    pub(crate) fn new(worktrees: Arc<dyn ProjectWorktrees>) -> Self {
        Self { worktrees }
    }

    /// `session`'s main agent works in the last of `paths` now; the change of its active
    /// worktree (or of the worktree it works in, a linked one), if any.
    pub(crate) fn attribute(
        &self,
        session: &mut Session,
        paths: &[PathBuf],
    ) -> Option<SessionWorkContextChanged> {
        if paths.is_empty() {
            return None;
        }
        let worktree = self
            .worktrees
            .worktree_containing(session.project_id(), paths)?;
        let kind = self.worktrees.kind_of(session.project_id(), &worktree);
        session.attribute_work(&worktree, kind)
    }
}
