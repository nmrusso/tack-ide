use std::path::Path;

/// Port: told when files an `ArtifactWatcher` follows change.
pub trait ArtifactChangeListener: Send + Sync {
    /// `paths` are relative to `root`, `/`-separated.
    fn changed(&self, root: &Path, paths: Vec<String>);
}
