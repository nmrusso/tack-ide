use std::path::Path;

/// Port: the folders the user trusts. Opening a folder is not trusting it: what can run code of
/// the folder on its own (a language server that builds the workspace, an agent CLI that loads
/// the project's hooks) asks here first.
pub trait TrustedRoots: Send + Sync {
    /// Whether `path` (absolute) is in a folder the user trusts. `false` when nothing is known
    /// about it or it cannot be resolved. May block (it resolves paths and may ask git).
    fn trusts(&self, path: &Path) -> bool;

    /// Whether `path` (absolute) is in a project the user has not trusted, as opposed to a
    /// folder nothing is known about: the trust of a folder related to it does not reach it. May
    /// block, as `trusts`.
    fn distrusts(&self, path: &Path) -> bool;
}
