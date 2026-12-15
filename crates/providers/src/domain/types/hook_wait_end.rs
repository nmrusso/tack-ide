/// How the wait of a hook for the app's decision ended, when the app sent none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookWaitEnd {
    /// It waited all it can (`ClaudePermissionRequest::DECISION_WAIT`) and said so before it ended:
    /// the CLI asks in its terminal now, if it did not before.
    RanOut,
    /// It went away without a word: the CLI killed it (the user answered with Esc, the turn was
    /// interrupted, the CLI exited), or it is from a version that says nothing.
    Cut,
}
