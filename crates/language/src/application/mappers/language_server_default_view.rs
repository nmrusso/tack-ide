use serde::Serialize;

use crate::domain::model::language_server_spec::LanguageServerSpec;

/// The built-in server of one language, for the UI: its command line and, when known, the
/// command that installs it (shown, never run).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServerDefaultView {
    pub command: String,
    pub args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub install_hint: Option<String>,
}

impl From<&LanguageServerSpec> for LanguageServerDefaultView {
    fn from(spec: &LanguageServerSpec) -> Self {
        Self {
            command: spec.program().to_owned(),
            args: spec.args().to_vec(),
            install_hint: Some(spec.install_command().to_owned()).filter(|hint| !hint.is_empty()),
        }
    }
}
