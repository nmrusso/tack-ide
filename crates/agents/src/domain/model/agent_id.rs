use std::fmt;

use crate::domain::types::agent_error::AgentError;

/// A Claude subagent's id as hooks report it (`agent_id`, e.g. `a4a24bec287c0acb5`).
///
/// 1–128 ASCII letters, digits, `-` or `_`: it names the subagent's transcript file
/// (`agent-<id>.jsonl`), so it can never point outside that folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentId(String);

impl AgentId {
    pub const MAX_LEN: usize = 128;

    /// Checks `raw` against the rules above.
    ///
    /// # Errors
    ///
    /// `InvalidAgentId` when `raw` is empty, longer than `MAX_LEN` or holds anything but ASCII
    /// letters, digits, `-` and `_`.
    pub fn parse(raw: &str) -> Result<Self, AgentError> {
        let valid = !raw.is_empty()
            && raw.len() <= Self::MAX_LEN
            && raw
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(AgentError::InvalidAgentId(raw.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AgentId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_agent_ids_are_valid() {
        let id = AgentId::parse("a4a24bec287c0acb5").expect("valid");
        assert_eq!(id.as_str(), "a4a24bec287c0acb5");
        assert!(AgentId::parse("agent_1-b").is_ok());
    }

    #[test]
    fn ids_that_could_leave_the_transcript_folder_are_rejected() {
        for raw in ["", "../x", "a/b", "a.b", "a b", "ä", &"a".repeat(129)] {
            assert!(
                matches!(AgentId::parse(raw), Err(AgentError::InvalidAgentId(id)) if id == raw),
                "{raw}"
            );
        }
    }
}
