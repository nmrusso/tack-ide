/// What a catalog item is, which says how it is used in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CatalogItemKind {
    /// A Claude Code skill (`skills/<name>/SKILL.md`) or a Codex skill: `/<name>` (Claude),
    /// `$<name>` (Codex).
    Skill,
    /// A Claude Code slash command (`commands/**/<name>.md`): `/<name>`.
    Command,
    /// A Claude Code subagent definition (`agents/<name>.md`): asked for in a prompt.
    Agent,
    /// A Codex custom prompt (`~/.codex/prompts/<name>.md`): `/prompts:<name>`.
    Prompt,
    /// A project's `AGENTS.md` (instructions Codex reads on its own; nothing to invoke).
    Instructions,
}

impl CatalogItemKind {
    /// Skills and commands share one namespace in Claude Code (both are `/<name>`); the rest
    /// have one each.
    pub fn namespace(self) -> u8 {
        match self {
            Self::Skill | Self::Command => 0,
            Self::Agent => 1,
            Self::Prompt => 2,
            Self::Instructions => 3,
        }
    }

    /// Between a skill and a command of the same name, the skill wins (and the display order of
    /// kinds within a source).
    pub fn rank(self) -> u8 {
        match self {
            Self::Skill => 0,
            Self::Command => 1,
            Self::Agent => 2,
            Self::Prompt => 3,
            Self::Instructions => 4,
        }
    }
}
