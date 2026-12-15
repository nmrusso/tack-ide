/// Whether the code host can be asked about a repository's pull requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HostAvailability {
    /// It answered.
    #[default]
    Ok,
    /// The `gh` CLI is not installed (not on the user's `PATH`).
    GhMissing,
    /// `gh` is installed but not logged in (`gh auth login`).
    NotAuthenticated,
    /// The repository has no GitHub remote `gh` knows.
    UnsupportedRemote,
}

impl HostAvailability {
    pub fn is_available(self) -> bool {
        self == Self::Ok
    }
}
