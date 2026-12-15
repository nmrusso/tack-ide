use std::path::PathBuf;

/// Something an artifact panel shows changed under a working tree: an agent updated a document,
/// ticked a task, the profile file was edited (on disk), or the project's workflow setting
/// changed in the app (`paths` empty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactsChanged {
    /// The watched working tree, as it was given to `WatchArtifacts`.
    pub root: PathBuf,
    /// What changed, relative to `root`, `/`-separated, sorted and without repeats; empty when
    /// the app's setting changed.
    pub paths: Vec<String>,
}
