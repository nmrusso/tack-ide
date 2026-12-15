use crate::domain::types::assist_error::AssistError;
use crate::domain::types::assist_failure::AssistFailure;
use crate::domain::types::assist_failure_kind::AssistFailureKind;
use crate::infrastructure::services::cli_process::CliStartError;

/// Who failed, for the messages: `Claude Code` / `claude` / how to log in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CliIdentity {
    pub(crate) name: &'static str,
    pub(crate) binary: &'static str,
    pub(crate) login_hint: &'static str,
}

const RATE_LIMITED: [&str; 8] = [
    "rate limit",
    "rate_limit",
    "ratelimit",
    "usage limit",
    "hit your limit",
    "429",
    "too many requests",
    "quota",
];

const NOT_AUTHENTICATED: [&str; 10] = [
    "not logged in",
    "/login",
    "codex login",
    "please log in",
    "invalid api key",
    "authentication",
    "unauthorized",
    "401",
    "oauth token",
    "credentials",
];

/// The most of the CLI's own message kept in ours.
const MAX_DETAIL: usize = 600;

impl CliIdentity {
    /// What a CLI's error message means for the user (`detail` is what it said).
    pub(crate) fn failure(&self, detail: &str) -> AssistFailure {
        let detail = shortened(detail.trim());
        let lower = detail.to_lowercase();
        if RATE_LIMITED.iter().any(|sign| lower.contains(sign)) {
            return AssistFailure::new(
                AssistFailureKind::RateLimited,
                format!(
                    "{} hit your account's rate or usage limit. Wait for it to reset, or switch provider. ({detail})",
                    self.name
                ),
            );
        }
        if NOT_AUTHENTICATED.iter().any(|sign| lower.contains(sign)) {
            return AssistFailure::new(
                AssistFailureKind::NotAuthenticated,
                format!(
                    "{} is not logged in. {}, then try again. ({detail})",
                    self.name, self.login_hint
                ),
            );
        }
        if detail.is_empty() {
            return AssistFailure::new(
                AssistFailureKind::Failed,
                format!("{} failed without saying why.", self.name),
            );
        }
        AssistFailure::new(
            AssistFailureKind::Failed,
            format!("{} failed: {detail}", self.name),
        )
    }

    pub(crate) fn missing(&self) -> AssistFailure {
        AssistFailure::new(
            AssistFailureKind::CliMissing,
            format!(
                "{} (`{}`) was not found on your login shell's PATH. Install it, or pick the other provider.",
                self.name, self.binary
            ),
        )
    }

    /// The CLI did not start: missing, else failed with `error` as the cause (the command's
    /// message adds it).
    pub(crate) fn not_started(&self, error: CliStartError) -> AssistError {
        match error {
            CliStartError::Missing => AssistError::not_started(self.missing(), None),
            error => AssistError::not_started(
                AssistFailure::new(
                    AssistFailureKind::Failed,
                    format!("{} could not be started", self.name),
                ),
                Some(Box::new(error)),
            ),
        }
    }

    pub(crate) fn timed_out(&self, after_secs: u64) -> AssistFailure {
        AssistFailure::new(
            AssistFailureKind::Timeout,
            format!(
                "{} did not answer within {after_secs} s. Try again, or raise the timeout in Settings → Assistant.",
                self.name
            ),
        )
    }

    #[expect(
        clippy::unused_self,
        reason = "asked of the CLI that failed, like every other failure; cancelling reads the same"
    )]
    pub(crate) fn cancelled(&self) -> AssistFailure {
        AssistFailure::new(AssistFailureKind::Cancelled, "Cancelled.")
    }

    /// It exited without an answer: what it said on stderr, else its exit code.
    pub(crate) fn no_answer(&self, code: Option<i32>, stderr: &str) -> AssistFailure {
        if stderr.trim().is_empty() {
            let code = code.map_or_else(|| "?".to_owned(), |code| code.to_string());
            return self.failure(&format!("it exited (code {code}) without an answer"));
        }
        self.failure(stderr)
    }
}

/// `text` on one line, cut to `MAX_DETAIL` characters.
fn shortened(text: &str) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= MAX_DETAIL {
        return one_line;
    }
    let cut: String = one_line.chars().take(MAX_DETAIL).collect();
    format!("{cut}…")
}
