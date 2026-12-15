use std::fmt;

/// What detecting the run configurations of one worktree may cost: its files are the
/// repository's, which nobody vouched for. Each limit is well over what large monorepos have, so
/// reaching one means a repository made to, or a search that was already partial (`Folders`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DetectionLimit {
    /// Packages read, Cargo and JavaScript ones together.
    Packages,
    /// Folders looked into by one search for packages.
    Folders,
    /// Entries of those folders.
    FolderEntries,
    /// Bytes of every manifest read, together.
    ManifestBytes,
    /// Comparisons of folder names with workspace globs by one search.
    GlobSteps,
    /// Package scripts and Cargo binaries listed.
    Runs,
    /// Package scripts or Cargo binaries listed of one manifest.
    RunsOfManifest,
    /// Workspace globs read.
    Globs,
    /// Characters of a workspace glob.
    GlobLength,
}

impl DetectionLimit {
    pub const COUNT: usize = 9;

    pub const fn allowed(self) -> usize {
        match self {
            // Large workspaces have some hundreds of packages; some name each one instead of
            // using a pattern.
            Self::Packages | Self::Globs => 1_000,
            // A `**` glob walks source folders too, so a big repository may reach this one:
            // packages sit near the top, and folders are looked into level by level. Of scripts
            // and binaries, five for each package.
            Self::Folders | Self::Runs => 5_000,
            // A hundred for each of those folders.
            Self::FolderEntries => 500_000,
            // 16 KiB for each package; most manifests have one or two.
            Self::ManifestBytes => 16 * 1024 * 1024,
            // Twenty for each folder and glob of a search with a thousand globs.
            Self::GlobSteps => 100_000_000,
            // A repository of exercises may have some hundreds of `src/bin` files.
            Self::RunsOfManifest => 500,
            Self::GlobLength => 256,
        }
    }
}

impl fmt::Display for DetectionLimit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self {
            Self::Packages => "packages",
            Self::Folders => "folders searched for packages",
            Self::FolderEntries => "entries of the folders searched",
            Self::ManifestBytes => "bytes of manifests",
            Self::GlobSteps => "steps matching workspace globs",
            Self::Runs => "scripts and binaries",
            Self::RunsOfManifest => "scripts or binaries of one manifest",
            Self::Globs => "workspace globs",
            Self::GlobLength => "characters of a workspace glob",
        };
        write!(formatter, "{} {what}", self.allowed())
    }
}
