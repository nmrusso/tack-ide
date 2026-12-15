/// Why a session is where it is (`Session::current_cwd`; TECHNICAL.md §3.5 Project, "Following
/// the session"). Only its main agent's own signals move it; the rest put it back where its CLI
/// was launched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocationSource {
    /// Where its CLI was launched (created, or restarted as a new CLI session).
    Launched,
    /// Brought back by the app (left by a previous run, or a set restored): at its launch folder,
    /// whatever moved it before; its CLI's first report places it again.
    Restored,
    /// Its main agent's own report (a Claude hook without `agent_id` of the main conversation,
    /// a Codex `notify`): `tool` is the tool the hook was about (`Bash` after a `cd`,
    /// `EnterWorktree`, `ExitWorktree`…), when it was about one.
    Agent { tool: Option<String> },
    /// Its CLI's own process folder (Codex, polled).
    ProcessDirectory,
}

impl LocationSource {
    /// Set by the session's main agent itself (a report, or its process's folder), not by the app.
    pub fn is_its_agents_own(&self) -> bool {
        matches!(self, Self::Agent { .. } | Self::ProcessDirectory)
    }
}
