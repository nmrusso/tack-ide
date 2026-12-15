/// Whether the user trusts the root a CLI runs in, and so what of the repository may take effect
/// in it: one answer for the project context and for the commands its git config names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootTrust {
    /// No project context, and git runs nothing the repository names.
    Untrusted,
    /// The project context loads when the request or Settings say so.
    Trusted { load_project_context: bool },
}
