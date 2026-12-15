/// Whether a pull request merges cleanly into its base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mergeable {
    Mergeable,
    Conflicting,
    /// The host has not computed it (yet).
    Unknown,
}
