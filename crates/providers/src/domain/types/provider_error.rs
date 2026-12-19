use thiserror::Error;

use crate::domain::types::provider_kind::ProviderKind;

/// Everything that can go wrong in the Provider module.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProviderError {
    #[error("unknown provider `{0}`")]
    UnknownProvider(String),
    #[error("`{}` is not installed (not found on PATH)", .0.binary_name())]
    NotInstalled(ProviderKind),
    #[error("this {0} launch needs a session id")]
    MissingSessionId(ProviderKind),
    #[error("{0} does not accept a session id at launch")]
    SessionIdNotSupported(ProviderKind),
    #[error("invalid session id `{0}`: it must be a UUID")]
    InvalidSessionId(String),
    #[error("the working directory must be an absolute path, got `{0}`")]
    RelativeWorkingDirectory(String),
    #[error("the activity hook needs absolute UTF-8 paths, got `{0}`")]
    InvalidHookPath(String),
    /// Claude's hook settings could not be written to their file (`HookSettingsFile`).
    #[error("cannot write the hook settings to {0}")]
    HookSettings(String),
    #[error("invalid launch options: {0}")]
    InvalidLaunchOptions(String),
    /// An extra argument repeats a flag the app passes itself (session id, resume, hooks).
    #[error("`{0}` is set by the app and cannot be an extra argument")]
    ReservedLaunchArgument(String),
    #[error("launch options for {options} cannot launch {provider}")]
    LaunchOptionsOfAnotherProvider {
        provider: ProviderKind,
        options: ProviderKind,
    },
}
