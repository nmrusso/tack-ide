use crate::domain::types::wait_reason::WaitReason;

/// What a report of a session's CLI (a Claude hook, a Codex `notify`) means for the session.
/// The mapping from each provider's signals lives with the adapter over the Provider module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionActivity {
    /// Its agent started or continued a turn.
    Working,
    /// Its agent needs the user.
    Waiting(WaitReason),
    /// Its terminal has been showing a permission prompt for some seconds (Claude's
    /// `permission_prompt` notification). It does not say whose: the main agent's request already
    /// made the session wait (`Waiting`), so a session it makes wait shows a subagent's.
    Prompted,
    /// Its agent finished its turn.
    Idle,
    /// Its CLI started a conversation (new, or a fresh one after `/clear`): the prompt waits for
    /// the user, and the report's CLI session id is its own from now on.
    Started,
    /// As `Started`, with a conversation it already had (`--resume`, `/resume`).
    Resumed,
    /// Its CLI is ending (the terminal's exit follows with the real code).
    Ended,
    /// A report that changes nothing (it still shows that the CLI reports its activity).
    Noted,
}

impl SessionActivity {
    /// Its CLI is in the conversation the report names from now on.
    pub(crate) fn starts_conversation(self) -> bool {
        matches!(self, Self::Started | Self::Resumed)
    }

    /// It shows that the conversation the report names has something in it: a turn started, or
    /// its CLI found it to resume. A finished turn or a wait does not (Claude also says it is idle
    /// at an empty prompt), and always comes after one that started.
    pub(crate) fn shows_a_conversation(self) -> bool {
        matches!(self, Self::Working | Self::Resumed)
    }
}
