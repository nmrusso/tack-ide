use serde::Serialize;

use crate::application::mappers::language_server_view::LanguageServerView;

/// What `open_language_document` found, for the UI:
/// `{ status: "ready", server, started }` (`started: false` when it was already running),
/// `{ status: "notInstalled", languageId, program, installCommand }` (nothing was started; the
/// app never installs it), `{ status: "untrusted", languageId, program }` (the server runs code of
/// the workspace and the user does not trust the folder: nothing was started; trusting its project
/// and opening the document again starts it) or `{ status: "unsupported", languageId }` (no
/// server for it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum EnsuredLanguageServerView {
    Ready {
        server: LanguageServerView,
        started: bool,
    },
    NotInstalled {
        language_id: String,
        program: String,
        install_command: String,
    },
    Untrusted {
        language_id: String,
        program: String,
    },
    Unsupported {
        language_id: String,
    },
}
