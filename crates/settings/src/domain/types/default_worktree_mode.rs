use serde::{Deserialize, Serialize};

/// The worktree mode a project gets when it is opened for the first time (the Project module's
/// `off` / `create` / `ask`; `off` by default: TECHNICAL.md R6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DefaultWorktreeMode {
    #[default]
    Off,
    Create,
    Ask,
}

impl DefaultWorktreeMode {
    /// The Project module's name of the mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Create => "create",
            Self::Ask => "ask",
        }
    }
}
