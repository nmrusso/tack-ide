/// Where the profile in effect for a working tree comes from, in order of precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowSource {
    /// The repository's own `.tack/workflow.toml`: it always wins.
    Repo,
    /// The profile (or preset) set for the project in the app.
    App,
    /// Turned off for the project in the app (and no repository file).
    Off,
    /// Nothing set: the convention the app recognized in the repository.
    Detected,
    /// Nothing set and nothing recognized.
    None,
}
