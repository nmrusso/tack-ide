//! Where Claude writes a subagent's transcript, from its session's transcript
//! (`<projects>/<project>/<session>.jsonl`): `<projects>/<project>/<session>/subagents/agent-<id>.jsonl`.

use std::path::{Path, PathBuf};

use crate::domain::model::agent_id::AgentId;

pub fn of(session_transcript: &Path, agent: &AgentId) -> PathBuf {
    session_transcript
        .with_extension("")
        .join("subagents")
        .join(format!("agent-{agent}.jsonl"))
}

/// Where Claude records a subagent's launch, next to its transcript: `agent-<id>.meta.json`.
pub fn meta_of(transcript: &Path) -> PathBuf {
    transcript.with_extension("meta.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_launch_record_sits_next_to_the_transcript() {
        let transcript = Path::new("/p/-tmp-repo/3f1c2a4e/subagents/agent-a4a24bec287c0acb5.jsonl");
        assert_eq!(
            meta_of(transcript),
            Path::new("/p/-tmp-repo/3f1c2a4e/subagents/agent-a4a24bec287c0acb5.meta.json")
        );
    }

    #[test]
    fn the_subagent_transcript_sits_in_the_session_folder() {
        let session = Path::new("/home/user/.claude/projects/-tmp-repo/3f1c2a4e.jsonl");
        let agent = AgentId::parse("a4a24bec287c0acb5").expect("id");
        assert_eq!(
            of(session, &agent),
            Path::new(
                "/home/user/.claude/projects/-tmp-repo/3f1c2a4e/subagents/agent-a4a24bec287c0acb5.jsonl"
            )
        );
    }
}
