use std::path::Path;

/// A Claude subagent as hooks name it: `agent_id` (e.g. `a4a24bec287c0acb5`) and `agent_type`
/// (e.g. `general-purpose`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeSubagent {
    pub agent_id: String,
    pub agent_type: Option<String>,
}

impl ClaudeSubagent {
    /// The subagent whose transcript `transcript` is (`<session>/subagents/agent-<id>.jsonl`),
    /// of `agent_type`; `None` for any other file (the main conversation's).
    pub fn of_transcript(transcript: &Path, agent_type: Option<String>) -> Option<Self> {
        let in_subagents = transcript
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|folder| folder == "subagents");
        let agent_id = transcript
            .file_name()?
            .to_str()?
            .strip_prefix("agent-")?
            .strip_suffix(".jsonl")?;
        (in_subagents && !agent_id.is_empty()).then(|| Self {
            agent_id: agent_id.to_owned(),
            agent_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transcript_under_subagents_names_its_subagent() {
        let fork = ClaudeSubagent::of_transcript(
            Path::new("/p/-repo/3f1c/subagents/agent-ab0f.jsonl"),
            Some("fork".to_owned()),
        );

        assert_eq!(
            fork,
            Some(ClaudeSubagent {
                agent_id: "ab0f".to_owned(),
                agent_type: Some("fork".to_owned()),
            })
        );
    }

    #[test]
    fn any_other_transcript_names_none() {
        for path in [
            "/p/-repo/3f1c.jsonl",
            "/p/-repo/3f1c/agent-ab0f.jsonl",
            "/p/-repo/3f1c/subagents/agent-.jsonl",
            "/p/-repo/3f1c/subagents/agent-ab0f.meta.json",
        ] {
            assert_eq!(
                ClaudeSubagent::of_transcript(Path::new(path), None),
                None,
                "{path}"
            );
        }
    }
}
