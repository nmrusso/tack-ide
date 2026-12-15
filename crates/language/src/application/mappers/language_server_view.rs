use serde::Serialize;

use crate::domain::model::language_server::LanguageServer;

/// A live language server as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServerView {
    pub id: String,
    /// The directory it analyses.
    pub root: String,
    /// Its name (the program, e.g. `rust-analyzer`).
    pub server: String,
    /// The LSP language ids it serves.
    pub languages: Vec<String>,
    /// Absolute paths of the documents the editor has open on it, sorted.
    pub documents: Vec<String>,
}

impl From<&LanguageServer> for LanguageServerView {
    fn from(server: &LanguageServer) -> Self {
        Self {
            id: server.id().to_string(),
            root: server.root().as_path().display().to_string(),
            server: server.spec().name().to_owned(),
            languages: server
                .spec()
                .languages()
                .iter()
                .map(|language| language.as_str().to_owned())
                .collect(),
            documents: server.documents().map(ToString::to_string).collect(),
        }
    }
}
