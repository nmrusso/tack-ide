use std::time::Duration;

use crate::domain::model::language_server_spec::LanguageServerSpec;

/// Port: what the user set for language servers (Settings → General and Language servers),
/// read on every use, so a change applies to the next server that starts or stops.
pub trait LanguageServerPreferences: Send + Sync {
    /// How long a server lives after its last document closes; `None`: the configured grace.
    fn stop_grace(&self) -> Option<Duration>;
    /// The servers the user chose, each taking over the languages it lists.
    fn servers(&self) -> Vec<LanguageServerSpec>;
}
