use std::path::PathBuf;

use crate::domain::types::claude_hook::ClaudeHook;

/// One Claude hook call: what it reported plus the context every payload carries.
///
/// - `claude_session_id`: Claude's own session id (the one passed with `--session-id`).
/// - `transcript_path`: the session's `.jsonl` transcript (`<claude_session_id>.jsonl`); subagent
///   transcripts live next to it in `<session>/subagents/agent-<id>.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeHookEvent {
    pub claude_session_id: Option<String>,
    pub transcript_path: Option<PathBuf>,
    pub cwd: Option<PathBuf>,
    pub hook: ClaudeHook,
}

impl ClaudeHookEvent {
    /// Whether the session's **main agent** fired it (TECHNICAL.md §3.5 Project, "Following the
    /// session"): not a hook of a subagent (its payload names an `agent_id`, or its transcript is
    /// a subagent's, as a background fork's is), nor one whose transcript is another
    /// conversation's than the `session_id` it names. Without a transcript or a session id
    /// nothing says otherwise: it is the main agent's.
    pub fn is_main_agent(&self) -> bool {
        self.hook.subagent().is_none() && !self.names_another_transcript()
    }

    /// Its transcript is not `<claude_session_id>.jsonl`, the main conversation's.
    fn names_another_transcript(&self) -> bool {
        let (Some(transcript), Some(session)) = (&self.transcript_path, &self.claude_session_id)
        else {
            return false;
        };
        transcript.file_stem().and_then(|stem| stem.to_str()) != Some(session.as_str())
    }
}
