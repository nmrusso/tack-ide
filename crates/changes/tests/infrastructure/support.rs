use std::path::{Path, PathBuf};
use std::sync::Arc;

use changes::wiring::ChangesHandlers;
use shared::TrustedRoots;
use test_support::{FakeTrustedRoots, ScratchDir, git, scratch_dir};

/// A temp repository on `main` (the test's own git runs isolated: `test_support::git`).
pub struct Repo {
    pub scratch: ScratchDir,
    pub root: PathBuf,
}

impl Repo {
    /// An empty repository (no commit yet).
    pub fn empty() -> Self {
        let scratch = scratch_dir();
        let root = scratch.folder("app");
        git(&root, &["init", "-q", "-b", "main"]);
        Self { scratch, root }
    }

    /// A repository whose `main` has one commit with `README.md` and `src/lib.rs`.
    pub fn with_initial_commit() -> Self {
        let repo = Self::empty();
        repo.write("README.md", "# app\n");
        repo.write("src/lib.rs", "pub fn one() {}\n");
        repo.commit_all("initial");
        repo
    }

    pub fn write(&self, path: &str, content: &str) {
        write_in(&self.root, path, content);
    }

    pub fn commit_all(&self, message: &str) {
        commit_all_in(&self.root, message);
    }

    /// A linked worktree at `<scratch>/<name>` on a new branch `name` from `main`.
    pub fn add_worktree(&self, name: &str) -> PathBuf {
        let path = self.scratch.path().join(name);
        git(
            &self.root,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                name,
                path.to_str().expect("utf-8"),
                "main",
            ],
        );
        path
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.root, args)
    }

    pub fn dir(&self) -> String {
        self.root.display().to_string()
    }
}

pub fn write_in(root: &Path, path: &str, content: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("dirs");
    std::fs::write(file, content).expect("write");
}

pub fn commit_all_in(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
}

/// The module in folders the user does not trust.
pub fn handlers() -> ChangesHandlers {
    handlers_trusting(Arc::new(FakeTrustedRoots::default()))
}

/// The module with the folders `trusted` trusts.
pub fn handlers_trusting(trusted: Arc<dyn TrustedRoots>) -> ChangesHandlers {
    ChangesHandlers::new(trusted)
}

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/infrastructure/fixtures")
        .join(name)
}
