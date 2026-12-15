/// A `Cargo.toml` of a worktree as detection reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CargoManifest {
    pub text: String,
    /// `src/main.rs` exists next to it.
    pub has_main: bool,
    /// The `src/bin/*.rs` files' stems.
    pub bin_files: Vec<String>,
}
