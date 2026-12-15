/// One page of Settings, as reset by `ResetSettings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    /// UI language, shell, default worktree mode, LSP idle grace, stall thresholds, resource total refresh.
    General,
    /// Font, theme, cursor, scrollback.
    Terminal,
    /// The shortcut overrides.
    Keyboard,
    /// The language → server command overrides.
    LanguageServers,
    /// The code assistant: provider, models, project context, timeout.
    Assistant,
}
