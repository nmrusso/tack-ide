use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use pulls::CodeHost;
use pulls::wiring::gh_code_host;
use shared::FixedProcessEnvironment;
use test_support::{ScratchDir, scratch_dir};

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/infrastructure/fixtures")
}

/// The fake `gh` (`test_support`'s fake program in its `gh` role).
pub fn fake_gh() -> PathBuf {
    test_support::fake_program_playing("gh")
}

/// A worktree folder the fake `gh` runs in and reads its answers from; removed on drop.
pub struct Worktree(ScratchDir);

impl Worktree {
    pub fn new() -> Self {
        Self(scratch_dir())
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    /// `gh pr list` prints the recorded `fixture`; `gh api graphql`, the recorded threads.
    pub fn listing(fixture: &str) -> Self {
        let worktree = Self::new();
        worktree.copy(fixture, "pr.json");
        worktree.copy("review_threads.json", "threads.json");
        worktree
    }

    /// `gh pr list` prints `stderr` and exits with `code`.
    pub fn failing(stderr: &str, code: i32) -> Self {
        let worktree = Self::new();
        worktree.write("pr.stderr", stderr);
        worktree.write("pr.code", &code.to_string());
        worktree
    }

    pub fn copy(&self, fixture: &str, as_name: &str) {
        fs::copy(fixtures().join(fixture), self.path().join(as_name)).expect("fixture copied");
    }

    pub fn write(&self, name: &str, content: &str) {
        self.0.write(name, content);
    }

    /// The arguments of every `gh` call, in order.
    pub fn calls(&self) -> Vec<String> {
        self.lines("calls")
    }

    /// `<cwd>|<GH_PROMPT_DISABLED>|<GH_PAGER>` of every call.
    pub fn environments(&self) -> Vec<String> {
        self.lines("environment")
    }

    fn lines(&self, name: &str) -> Vec<String> {
        fs::read_to_string(self.path().join(name))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

/// The production adapter over `program`, with `path` as the login environment's `PATH`.
pub fn host_at(program: PathBuf, path: &str, timeout: Duration) -> Arc<dyn CodeHost> {
    let environment = FixedProcessEnvironment::new(vec![("PATH".to_owned(), path.to_owned())]);
    gh_code_host(program, Arc::new(environment), timeout)
}

/// The production adapter over `program`, the login environment without a `PATH`.
pub fn host_without_path(program: PathBuf, timeout: Duration) -> Arc<dyn CodeHost> {
    let environment =
        FixedProcessEnvironment::new(vec![("HOME".to_owned(), "/nowhere".to_owned())]);
    gh_code_host(program, Arc::new(environment), timeout)
}

/// The production adapter over the fake `gh`.
pub fn host() -> Arc<dyn CodeHost> {
    host_at(
        fake_gh(),
        &test_support::system_search_path(),
        Duration::from_secs(10),
    )
}
