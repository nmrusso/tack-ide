/// Why a session's CLI waits for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WaitReason {
    /// It asks to run a tool (Claude's `permission_prompt`).
    Permission,
    /// It asks the user a question (Claude's `AskUserQuestion` tool, an MCP elicitation).
    Question,
    /// It asks the user to approve a plan (Claude's `ExitPlanMode` tool).
    PlanApproval,
    /// It needs the user for a reason the app does not know.
    Unknown,
}
