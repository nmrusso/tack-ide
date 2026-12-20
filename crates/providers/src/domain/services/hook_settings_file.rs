use std::path::Path;

use crate::domain::types::provider_error::ProviderError;

/// Where Claude's hook settings are handed over when its command line names a file
/// (`ActivityHook::settings_file`) instead of holding the JSON.
pub trait HookSettingsFile: Send + Sync {
    /// Makes `file` hold `settings`, readable by the user only; a file that holds them already is
    /// left as it is (a running Claude may read it).
    ///
    /// # Errors
    ///
    /// `HookSettings` when the file cannot be written.
    fn write(&self, file: &Path, settings: &str) -> Result<(), ProviderError>;
}
