use serde_json::Value;

/// The app's answer to a Claude `PermissionRequest` (sent to the waiting hook, which hands it to
/// the CLI as `hookSpecificOutput.decision`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionDecision {
    /// The call runs. `updated_input` replaces its input (`AskUserQuestion`: the questions with
    /// their `answers`); `updated_permissions` are rules to keep (Claude's suggestions, echoed).
    Allow {
        updated_input: Option<Value>,
        updated_permissions: Vec<Value>,
    },
    /// The call does not run; `message` tells the agent why (for a plan: what to change).
    /// `interrupt` also stops the agent's turn.
    Deny { message: String, interrupt: bool },
}
