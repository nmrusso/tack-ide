use crate::domain::types::conversation_presence::ConversationPresence;

/// Whether a launch starts a new CLI session or resumes one the CLI already has
/// (TECHNICAL.md §3.5 Provider, `launch_plan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaunchMode {
    /// A new CLI session (Claude: under the id the app chose).
    New,
    /// The CLI session with the given id, conversation included.
    Resume,
}

impl LaunchMode {
    /// The launch that works for a CLI session whose conversation is `presence`: resuming one that
    /// is missing fails, so it starts anew. One that could not be looked up is resumed.
    pub(crate) fn for_conversation(self, presence: ConversationPresence) -> Self {
        match (self, presence) {
            (Self::Resume, ConversationPresence::Missing) => Self::New,
            (mode, _) => mode,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_resume_of_a_missing_conversation_becomes_a_new_session() {
        use ConversationPresence::{Exists, Missing, Unknown};

        assert_eq!(
            LaunchMode::Resume.for_conversation(Missing),
            LaunchMode::New
        );
        for presence in [Exists, Unknown] {
            assert_eq!(
                LaunchMode::Resume.for_conversation(presence),
                LaunchMode::Resume
            );
        }
        for presence in [Exists, Missing, Unknown] {
            assert_eq!(LaunchMode::New.for_conversation(presence), LaunchMode::New);
        }
    }
}
