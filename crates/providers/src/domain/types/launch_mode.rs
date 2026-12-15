/// Whether a launch starts a new CLI session or resumes one the CLI already has
/// (TECHNICAL.md §3.5 Provider, `launch_plan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaunchMode {
    /// A new CLI session (Claude: under the id the app chose).
    New,
    /// The CLI session with the given id, conversation included.
    Resume,
}
