use providers::ClaudeTool;

/// What a pending request asks of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestKind {
    /// Whether a tool call may run.
    Permission,
    /// Questions to answer (Claude's `AskUserQuestion`).
    Question,
    /// A plan to approve (Claude's `ExitPlanMode`). From the app it can only be sent back with
    /// feedback ("keep planning"); approving it needs the terminal: Claude ignores an allow on
    /// `ExitPlanMode` (TECHNICAL.md §3.5 Inbox).
    Plan,
    /// It waits in its terminal and the app cannot answer for it: open it (a Codex session, or a
    /// Claude subagent's request whose hook waited in full).
    OpenSession,
}

impl RequestKind {
    /// The kind of a Claude permission request for `tool_name`.
    pub fn of_tool(tool_name: &str) -> Self {
        match ClaudeTool::from_name(tool_name) {
            Some(ClaudeTool::AskUserQuestion) => Self::Question,
            Some(ClaudeTool::ExitPlanMode) => Self::Plan,
            _ => Self::Permission,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_and_plans_have_their_own_kind() {
        assert_eq!(
            RequestKind::of_tool("AskUserQuestion"),
            RequestKind::Question
        );
        assert_eq!(RequestKind::of_tool("ExitPlanMode"), RequestKind::Plan);
        assert_eq!(RequestKind::of_tool("Bash"), RequestKind::Permission);
        assert_eq!(
            RequestKind::of_tool("mcp__github__create_issue"),
            RequestKind::Permission
        );
    }
}
