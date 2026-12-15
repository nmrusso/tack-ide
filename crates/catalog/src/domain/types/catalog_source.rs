use std::fmt;

/// Where a catalog item is defined.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CatalogSource {
    /// The working tree's own `.claude/` (a worktree's copies, when the session works in one).
    Project,
    /// The user's `~/.claude/`.
    User,
    /// An enabled Claude Code plugin, by its name; its items are namespaced `<plugin>:<name>`.
    Plugin(String),
    /// Codex: `~/.codex/prompts`, `~/.codex/skills` and the project's `AGENTS.md`.
    Codex,
}

impl CatalogSource {
    /// Where its items are shown: project, user, plugins, Codex. (Which definition wins a name
    /// is `CatalogItem`'s rule, by kind.)
    pub fn display_order(&self) -> u8 {
        match self {
            Self::Project => 0,
            Self::User => 1,
            Self::Plugin(_) => 2,
            Self::Codex => 3,
        }
    }

    pub fn is_codex(&self) -> bool {
        matches!(self, Self::Codex)
    }

    /// The plugin's name, for a plugin's item.
    pub fn plugin(&self) -> Option<&str> {
        match self {
            Self::Plugin(name) => Some(name),
            _ => None,
        }
    }
}

impl fmt::Display for CatalogSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project => formatter.write_str("project"),
            Self::User => formatter.write_str("user"),
            Self::Plugin(name) => write!(formatter, "plugin {name}"),
            Self::Codex => formatter.write_str("codex"),
        }
    }
}
