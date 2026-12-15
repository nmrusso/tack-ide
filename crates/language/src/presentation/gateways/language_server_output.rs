use serde::Serialize;

/// What a server's `Channel` carries to the editor, in order: `{ kind: "message", message }` —
/// one JSON-RPC message (body only) — any number of times, then, when its process ends, one
/// `{ kind: "exited", exitCode }` or `{ kind: "killed" }` (ended by a signal). Nothing follows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LanguageServerOutput {
    Message { message: String },
    Exited { exit_code: i32 },
    Killed,
}

impl LanguageServerOutput {
    pub(crate) fn ended(exit_code: Option<i32>) -> Self {
        match exit_code {
            Some(exit_code) => Self::Exited { exit_code },
            None => Self::Killed,
        }
    }
}
