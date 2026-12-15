use std::path::Path;
use std::process::Command;

/// `git` in `dir`, isolated from the machine it runs on: the user's and the system's config are
/// ignored (no `commit.gpgsign`, `core.hooksPath` or aliases from them), a repository named by
/// the environment (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, set when run from a git hook)
/// is never used, it never prompts, and commits are made as a fixed identity.
pub fn isolated_git(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    command
}

/// Runs `git args` in `dir` (isolated, see [`isolated_git`]); panics unless it succeeds.
/// Returns its standard output, trimmed.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = isolated_git(dir).args(args).output().expect("git runs");
    if !output.status.success() {
        panic!(
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}
