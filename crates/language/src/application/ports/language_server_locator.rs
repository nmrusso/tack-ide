use std::path::PathBuf;

/// Port: which language servers are installed. Never installs anything.
pub trait LanguageServerLocator: Send + Sync {
    /// The executable for `program`: a bare name is looked up on the search path (`PATH`), an
    /// absolute path is taken as is. `None` when it is not there. Cheap: no process is started.
    fn locate(&self, program: &str) -> Option<PathBuf>;
}
