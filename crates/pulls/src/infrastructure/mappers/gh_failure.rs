use crate::domain::types::host_answer::HostAnswer;
use crate::domain::types::host_availability::HostAvailability;

/// What a `gh` call that exited with `code` and printed `stderr` means: GitHub cannot be asked
/// about this repository (not a GitHub remote, not logged in), it refused for too many requests,
/// or it failed for another reason.
pub(crate) fn host_failure(code: Option<i32>, stderr: &str) -> HostAnswer {
    let said = stderr.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| said.contains(word));
    // Before the login check: gh suggests `gh auth login --hostname` for an unknown host too.
    if says(&[
        "none of the git remotes",
        "no git remotes found",
        "not a known github host",
        "could not determine base repo",
    ]) {
        return HostAnswer::Unavailable(HostAvailability::UnsupportedRemote);
    }
    if says(&[
        "rate limit",
        "http 429",
        "abuse detection",
        "submitted too quickly",
    ]) {
        return HostAnswer::RateLimited;
    }
    if code == Some(4)
        || says(&[
            "gh auth login",
            "not logged in",
            "authentication required",
            "bad credentials",
            "http 401",
        ])
    {
        return HostAnswer::Unavailable(HostAvailability::NotAuthenticated);
    }
    let reason = stderr.lines().next().unwrap_or_default().trim();
    HostAnswer::Failed(if reason.is_empty() {
        format!(
            "gh exited with {}",
            code.map_or_else(|| "a signal".to_owned(), |code| code.to_string())
        )
    } else {
        reason.to_owned()
    })
}
