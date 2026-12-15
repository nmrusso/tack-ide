/// A Claude Code tool the app tells apart, by the name hooks give it (`tool_name`). Any other
/// tool (MCP tools, tools newer than the app) has no variant: `from_name` gives `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClaudeTool {
    /// Launches a subagent.
    Agent,
    /// Asks the user questions (the CLI shows them and waits).
    AskUserQuestion,
    Bash,
    Edit,
    /// Proposes a plan for the user to approve (the CLI shows it and waits).
    ExitPlanMode,
    Glob,
    Grep,
    MultiEdit,
    NotebookEdit,
    NotebookRead,
    Read,
    Skill,
    /// The `Agent` tool's name in older CLIs.
    Task,
    TodoWrite,
    WebFetch,
    WebSearch,
    Write,
}

impl ClaudeTool {
    /// Every tool, in the order of the variants.
    pub const ALL: [Self; 17] = [
        Self::Agent,
        Self::AskUserQuestion,
        Self::Bash,
        Self::Edit,
        Self::ExitPlanMode,
        Self::Glob,
        Self::Grep,
        Self::MultiEdit,
        Self::NotebookEdit,
        Self::NotebookRead,
        Self::Read,
        Self::Skill,
        Self::Task,
        Self::TodoWrite,
        Self::WebFetch,
        Self::WebSearch,
        Self::Write,
    ];

    /// The tool hooks name `name`; `None` for a tool the app does not tell apart.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }

    /// Its name as hooks give it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::AskUserQuestion => "AskUserQuestion",
            Self::Bash => "Bash",
            Self::Edit => "Edit",
            Self::ExitPlanMode => "ExitPlanMode",
            Self::Glob => "Glob",
            Self::Grep => "Grep",
            Self::MultiEdit => "MultiEdit",
            Self::NotebookEdit => "NotebookEdit",
            Self::NotebookRead => "NotebookRead",
            Self::Read => "Read",
            Self::Skill => "Skill",
            Self::Task => "Task",
            Self::TodoWrite => "TodoWrite",
            Self::WebFetch => "WebFetch",
            Self::WebSearch => "WebSearch",
            Self::Write => "Write",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_name_the_modules_tell_apart_has_its_tool() {
        let named = [
            ("Agent", ClaudeTool::Agent),
            ("AskUserQuestion", ClaudeTool::AskUserQuestion),
            ("Bash", ClaudeTool::Bash),
            ("Edit", ClaudeTool::Edit),
            ("ExitPlanMode", ClaudeTool::ExitPlanMode),
            ("Glob", ClaudeTool::Glob),
            ("Grep", ClaudeTool::Grep),
            ("MultiEdit", ClaudeTool::MultiEdit),
            ("NotebookEdit", ClaudeTool::NotebookEdit),
            ("NotebookRead", ClaudeTool::NotebookRead),
            ("Read", ClaudeTool::Read),
            ("Skill", ClaudeTool::Skill),
            ("Task", ClaudeTool::Task),
            ("TodoWrite", ClaudeTool::TodoWrite),
            ("WebFetch", ClaudeTool::WebFetch),
            ("WebSearch", ClaudeTool::WebSearch),
            ("Write", ClaudeTool::Write),
        ];

        for (name, tool) in named {
            assert_eq!(ClaudeTool::from_name(name), Some(tool), "{name}");
            assert_eq!(tool.name(), name);
        }
        assert_eq!(named.len(), ClaudeTool::ALL.len());
    }

    #[test]
    fn other_tools_have_none() {
        for name in ["mcp__github__create_issue", "bash", "", "EnterWorktree"] {
            assert_eq!(ClaudeTool::from_name(name), None, "{name}");
        }
    }
}
