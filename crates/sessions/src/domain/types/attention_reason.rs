use crate::domain::types::wait_reason::WaitReason;

/// Why a session asks for the user's attention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionReason {
    /// Its agent waits for the user.
    Waiting(WaitReason),
    /// Its terminal shows a permission prompt that is not its main agent's: a subagent's, which
    /// may have asked for attention already.
    Prompted,
    /// Its agent finished a long turn.
    Finished,
}
