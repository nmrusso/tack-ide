use std::path::PathBuf;

use agents::AgentId;

/// Whose work the annotations are about: the session's own, or a subagent's (named, when the
/// app still knows it), in `worktree` when it is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationTarget {
    Session {
        worktree: Option<PathBuf>,
    },
    Subagent {
        agent_id: AgentId,
        agent_type: Option<String>,
        description: Option<String>,
        worktree: Option<PathBuf>,
    },
}
