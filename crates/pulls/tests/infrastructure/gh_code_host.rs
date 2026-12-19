use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use pulls::{
    BranchKey, CheckState, ChecksState, HostAnswer, HostAvailability, Mergeable, PullRequestState,
    PullRequestStatus, ReviewDecision,
};
use test_support::git;

use crate::support::{Worktree, fake_gh, fixtures, host, host_at, host_without_path};

/// The branch `login` of a repository nothing is asked from while its worktree is there.
fn login() -> BranchKey {
    BranchKey::new("/work/app/.git", "login")
}

fn pull_request(answer: HostAnswer) -> PullRequestStatus {
    match answer {
        HostAnswer::PullRequest(status) => *status,
        other => panic!("expected a pull request, got {other:?}"),
    }
}

fn names_in(status: &PullRequestStatus, state: CheckState) -> Vec<&str> {
    status
        .checks
        .iter()
        .filter(|check| check.state == state)
        .map(|check| check.name.as_str())
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn an_open_pull_request_with_passing_checks_and_its_unresolved_threads() {
    let worktree = Worktree::listing("open_passing.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert_eq!(status.number, 42);
    assert_eq!(status.title, "Add login");
    assert_eq!(status.url, "https://github.com/acme/app/pull/42");
    assert_eq!(status.state, PullRequestState::Open);
    assert!(!status.is_draft);
    assert_eq!(
        (status.head_branch.as_str(), status.base_branch.as_str()),
        ("login", "main")
    );
    assert_eq!(
        status.head_commit.as_deref(),
        Some("4b825dc642cb6eb9a060e54bf8d69288fbee4904")
    );
    assert_eq!(status.review_decision, Some(ReviewDecision::Approved));
    assert_eq!(status.mergeable, Mergeable::Mergeable);
    assert_eq!(status.updated_at.as_deref(), Some("2026-12-14T10:05:00Z"));
    assert_eq!(status.unresolved_threads, Some(2));
    assert_eq!(status.checks_summary().state(), ChecksState::Passing);
    assert_eq!(
        names_in(&status, CheckState::Passing),
        ["build", "ci/deploy-preview"]
    );
    let build = &status.checks[0];
    assert_eq!(build.conclusion.as_deref(), Some("success"));
    assert_eq!(
        build.url.as_deref(),
        Some("https://github.com/acme/app/actions/runs/101/job/201")
    );
    assert_eq!(build.started_at.as_deref(), Some("2026-12-14T10:01:00Z"));
    assert_eq!(build.completed_at.as_deref(), Some("2026-12-14T10:03:10Z"));
    let preview = &status.checks[1];
    assert_eq!(
        preview.url.as_deref(),
        Some("https://preview.example.com/42")
    );

    let calls = worktree.calls();
    assert_eq!(calls.len(), 2);
    assert!(
        calls[0].starts_with("pr list --head login --state all --limit 10 --json number,"),
        "{}",
        calls[0]
    );
    assert!(
        calls[1].starts_with("api graphql -f query="),
        "{}",
        calls[1]
    );
    assert!(
        calls[1].ends_with("-f url=https://github.com/acme/app/pull/42"),
        "{}",
        calls[1]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn failing_checks_count_failures_timeouts_and_leave_skipped_ones_out() {
    let worktree = Worktree::listing("failing.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    let summary = status.checks_summary();
    assert_eq!(summary.state(), ChecksState::Failing);
    assert_eq!(
        (
            summary.failing,
            summary.passing,
            summary.skipped,
            summary.pending
        ),
        (2, 1, 1, 0)
    );
    assert_eq!(names_in(&status, CheckState::Failing), ["test", "e2e"]);
    let e2e = status
        .checks
        .iter()
        .find(|check| check.name == "e2e")
        .expect("e2e");
    assert_eq!(e2e.conclusion.as_deref(), Some("timed_out"));
    assert_eq!(
        status.review_decision,
        Some(ReviewDecision::ChangesRequested)
    );
    assert_eq!(status.mergeable, Mergeable::Conflicting);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn pending_checks_without_times_or_links_have_none() {
    let worktree = Worktree::listing("pending.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert_eq!(status.checks_summary().state(), ChecksState::Pending);
    assert_eq!(
        names_in(&status, CheckState::Pending),
        ["build", "deploy", "ci/external"]
    );
    let build = &status.checks[0];
    assert_eq!(build.conclusion.as_deref(), Some("in_progress"));
    assert_eq!(build.completed_at, None, "gh's zero time is no time");
    let deploy = &status.checks[1];
    assert_eq!(deploy.conclusion.as_deref(), Some("queued"));
    assert_eq!(
        (deploy.url.as_deref(), deploy.started_at.as_deref()),
        (None, None)
    );
    assert_eq!(status.checks[2].url, None);
    assert_eq!(status.review_decision, Some(ReviewDecision::ReviewRequired));
    assert_eq!(status.mergeable, Mergeable::Unknown);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_draft_without_checks_nor_required_reviews() {
    let worktree = Worktree::listing("draft.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert!(status.is_draft);
    assert_eq!(status.state, PullRequestState::Open);
    assert_eq!(status.base_branch, "develop");
    assert!(status.checks.is_empty());
    assert_eq!(status.checks_summary().state(), ChecksState::None);
    assert_eq!(status.review_decision, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_merged_pull_request_is_the_newest_and_its_threads_are_not_asked_for() {
    let worktree = Worktree::listing("merged.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert_eq!(status.number, 46);
    assert_eq!(status.state, PullRequestState::Merged);
    assert_eq!(status.unresolved_threads, None);
    assert_eq!(worktree.calls().len(), 1, "no `gh api graphql`");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_open_pull_request_wins_over_a_newer_closed_one_and_unknown_fields_are_ignored() {
    let worktree = Worktree::listing("open_after_closed.json");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert_eq!(status.number, 47);
    assert!(status.checks.is_empty(), "a null rollup is no checks");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_branch_without_pull_request() {
    let worktree = Worktree::listing("no_pull_request.json");

    assert_eq!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::NoPullRequest
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn threads_that_cannot_be_read_are_unknown_not_a_failure() {
    let worktree = Worktree::new();
    worktree.copy("open_passing.json", "pr.json");
    worktree.write("threads.stderr", "GraphQL: Something went wrong");
    worktree.write("threads.code", "1");

    let status = pull_request(host().pull_request(worktree.path(), &login()));

    assert_eq!(status.unresolved_threads, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn not_logged_in_is_not_authenticated() {
    let worktree = Worktree::failing(
        "To get started with GitHub CLI, please run:  gh auth login\n\
         Alternatively, populate the GH_TOKEN environment variable with a GitHub API authentication token.",
        4,
    );

    assert_eq!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::Unavailable(HostAvailability::NotAuthenticated)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_remote_that_is_not_github_is_unsupported() {
    let worktree = Worktree::failing(
        "none of the git remotes configured for this repository point to a known GitHub host. \
         To tell gh about a new GitHub host, please use `gh auth login --hostname`",
        1,
    );

    assert_eq!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::Unavailable(HostAvailability::UnsupportedRemote)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_repository_without_remotes_is_unsupported() {
    let worktree = Worktree::failing("no git remotes found", 1);

    assert_eq!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::Unavailable(HostAvailability::UnsupportedRemote)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_rate_limit_is_told_apart() {
    for message in [
        "GraphQL: API rate limit exceeded for user ID 1234.",
        "HTTP 403: You have exceeded a secondary rate limit.",
    ] {
        let worktree = Worktree::failing(message, 1);
        assert_eq!(
            host().pull_request(worktree.path(), &login()),
            HostAnswer::RateLimited,
            "{message}"
        );
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn any_other_failure_says_why() {
    let worktree = Worktree::failing("error connecting to api.github.com\ncheck your internet", 1);

    assert_eq!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::Failed("error connecting to api.github.com".to_owned())
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn output_that_is_not_the_expected_json_is_a_failure() {
    let worktree = Worktree::new();
    worktree.write("pr.json", "Showing 1 of 1 pull request");

    assert!(matches!(
        host().pull_request(worktree.path(), &login()),
        HostAnswer::Failed(reason) if reason.contains("gh pr list")
    ));
}

#[test]
fn gh_missing_from_the_login_path_or_at_its_path() {
    let worktree = Worktree::listing("open_passing.json");
    let empty = Worktree::new();

    let on_path = host_at(
        PathBuf::from("gh"),
        &empty.path().display().to_string(),
        Duration::from_secs(5),
    );
    let at_path = host_at(
        empty.path().join("gh"),
        "/usr/bin:/bin",
        Duration::from_secs(5),
    );

    for host in [on_path, at_path] {
        assert_eq!(
            host.pull_request(worktree.path(), &login()),
            HostAnswer::Unavailable(HostAvailability::GhMissing)
        );
    }
    assert!(worktree.calls().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: the environment is read the Unix way (login shell, `:` in PATH)"
)]
fn a_login_environment_without_a_path_looks_gh_up_on_the_apps_own() {
    let worktree = Worktree::new();
    // `true` stands for `gh` (never the real one): on the app's PATH, it runs instead of missing.
    let host = host_without_path(PathBuf::from("true"), Duration::from_secs(5));

    let answer = host.pull_request(worktree.path(), &login());

    assert_ne!(answer, HostAnswer::Unavailable(HostAvailability::GhMissing));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn gh_is_found_on_the_login_path() {
    let worktree = Worktree::listing("no_pull_request.json");
    let bin = fixtures().join("bin");
    let path = format!("{}:/usr/bin:/bin", bin.display());

    let host = host_at(PathBuf::from("gh"), &path, Duration::from_secs(5));

    assert_eq!(
        host.pull_request(worktree.path(), &login()),
        HostAnswer::NoPullRequest
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn gh_runs_in_the_worktree_without_prompts_nor_pager() {
    let worktree = Worktree::listing("no_pull_request.json");

    host().pull_request(worktree.path(), &login());

    assert_eq!(
        worktree.environments(),
        [format!("{}|1|cat", worktree.path().display())]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn the_git_gh_runs_does_not_run_the_repositorys_commands() {
    let worktree = Worktree::listing("no_pull_request.json");
    let marker = worktree.path().join("marker");
    let command = format!("echo ran >> '{}'; false", marker.display());
    git(worktree.path(), &["init", "-q"]);
    git(worktree.path(), &["config", "core.fsmonitor", &command]);
    git(worktree.path(), &["status", "--porcelain"]);
    fs::remove_file(&marker).expect("plain git runs it");
    worktree.write("pr.git", "");

    host().pull_request(worktree.path(), &login());

    assert!(worktree.path().join("git-status").is_file(), "gh ran git");
    assert!(!marker.exists(), "gh's git ran core.fsmonitor");
    let limits = fs::read_to_string(worktree.path().join("git-limits")).expect("recorded");
    assert_eq!(limits, "/dev/null|\n", "no hooks, no transport");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_gh_that_does_not_finish_in_time_is_killed() {
    let worktree = Worktree::listing("no_pull_request.json");
    worktree.write("pr.sleep", "30");
    let host = host_at(fake_gh(), "/usr/bin:/bin", Duration::from_millis(300));

    let started = Instant::now();
    let answer = host.pull_request(worktree.path(), &login());

    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(
        matches!(&answer, HostAnswer::Failed(reason) if reason.contains("did not finish")),
        "{answer:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_worktree_that_is_gone_is_asked_about_from_its_repository() {
    let worktree = Worktree::listing("open_passing.json");
    git(worktree.path(), &["init", "-q"]);
    git(
        worktree.path(),
        &["remote", "add", "origin", "https://github.com/acme/app.git"],
    );
    let repository = worktree.path().join(".git");
    for answer in ["pr.json", "threads.json"] {
        fs::copy(worktree.path().join(answer), repository.join(answer)).expect("answer copied");
    }
    fs::write(repository.join("pr.remotes"), "").expect("remotes asked for");

    let gone = worktree.path().join(".claude/worktrees/login");
    let key = BranchKey::new(&repository, "login");
    let status = pull_request(host().pull_request(&gone, &key));

    assert_eq!(status.number, 42);
    // The git `gh` runs knows its remotes there, though it takes no repository it finds itself in.
    let remotes = fs::read_to_string(repository.join("git-remotes")).expect("git ran");
    assert!(
        remotes.contains("https://github.com/acme/app.git"),
        "{remotes}"
    );
}
