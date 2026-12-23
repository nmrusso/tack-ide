/// What an `Agent` call answered (its `PostToolUse`'s `tool_response`): `status` as Claude
/// sent it (`completed`: the subagent ended; `async_launched`, `forked`: it goes on in the
/// background) and the `agent_id` of the subagent it launched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeAgentAnswer {
    pub status: Option<String>,
    pub agent_id: Option<String>,
}

impl ClaudeAgentAnswer {
    /// The subagent ended. Any other status, one this version does not know included, says
    /// nothing about its end.
    pub fn is_completed(&self) -> bool {
        self.status.as_deref() == Some("completed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_completed_answer_says_the_subagent_ended() {
        let answer = |status: Option<&str>| ClaudeAgentAnswer {
            status: status.map(str::to_owned),
            agent_id: Some("a1".to_owned()),
        };

        assert!(answer(Some("completed")).is_completed());
        for other in [Some("async_launched"), Some("forked"), Some("new"), None] {
            assert!(!answer(other).is_completed(), "{other:?}");
        }
    }
}
