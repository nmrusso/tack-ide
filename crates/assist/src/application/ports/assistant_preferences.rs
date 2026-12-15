use crate::domain::model::assistant_defaults::AssistantDefaults;

/// Port: Settings → Assistant, read on every request (a change applies to the next one).
pub trait AssistantPreferences: Send + Sync {
    /// The current settings; their defaults when they cannot be read.
    fn defaults(&self) -> AssistantDefaults;
}
