/// Where a project keeps its workflow profile, relative to its root. New profiles and exports
/// are written here.
pub(crate) const PROFILE_FILE: &str = ".tack/workflow.toml";

/// Where builds from before the rename to Tack IDE kept the profile. Still read when
/// `PROFILE_FILE` is missing (and watched), never written.
pub(crate) const LEGACY_PROFILE_FILE: &str = ".aiside/workflow.toml";

/// The profile files a project may have, in the order they win.
pub(crate) const PROFILE_FILES: [&str; 2] = [PROFILE_FILE, LEGACY_PROFILE_FILE];

/// The top-level entry of a profile file (watched so profile edits reach the UI).
pub(crate) fn profile_dir(file: &str) -> &str {
    file.split('/').next().unwrap_or(file)
}

/// The newest profile format version this app understands (2 added `[feature]` and
/// `{feature}`); every older one is read too.
pub(crate) const SUPPORTED_PROFILE_VERSION: u32 = 2;
