use std::path::PathBuf;

/// The content of the regular file at `path`, exactly there: canonical, no link anywhere in it.
/// Not exposed to the UI: `path` is under no root the module checks, so whoever asks (the
/// Documents module) vouches that it may be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadExactFileQuery {
    pub path: PathBuf,
}
