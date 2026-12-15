/// Why a request ended without a result, for the UI to say what to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistFailureKind {
    /// The CLI is not installed (not on the login-shell `PATH`).
    CliMissing,
    /// The CLI is not logged in (`claude` → `/login`, `codex login`).
    NotAuthenticated,
    /// The account's rate or usage limit was hit.
    RateLimited,
    /// No answer within the configured timeout (the process was stopped).
    Timeout,
    /// The user cancelled it (the process was stopped).
    Cancelled,
    /// The answer did not follow the expected format (Edit: the markers are missing).
    BadOutput,
    /// Anything else: the CLI failed (its message says why).
    Failed,
}
