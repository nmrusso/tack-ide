//! An ignore file or a git pointer file that is a link, a device, a FIFO or oversized is skipped,
//! and the other rules keep applying, whether the folder is listed, walked (find files) or
//! watched.
//!
//! Each case runs in a child process with little address space and a deadline: reading an
//! endless device, or waiting for a FIFO's writer, fails that child and never the machine.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use test_support::unix::symlink;

use files::{FindFilesQuery, ListDirectoryQuery, WatchRootCommand};
use test_support::{TIMEOUT, eventually};

use crate::support::{Real, Scratch, changed_paths, real};

/// Set only for the child: the root it lists, walks and watches.
const CHILD_ROOT: &str = "TACK_FILES_IGNORE_BOUNDS_TEST_ROOT";
/// The address space the child gets, in KiB (1 GiB).
const CHILD_ADDRESS_SPACE: &str = "1048576";
/// Over any limit on what is read of an ignore or pointer file.
const OVERSIZED: usize = 4 * 1024 * 1024;

/// A folder whose `.gitignore` and `.ignore` both leave `*.tmp` out, and a subfolder whose
/// `.gitignore` leaves `*.log` out. The rule a case puts in the file it breaks, `keep*`, must
/// never apply.
fn project() -> Scratch {
    let scratch = Scratch::new();
    scratch.write(".gitignore", "*.tmp\n");
    scratch.write(".ignore", "*.tmp\n");
    scratch.write("keep.txt", "");
    scratch.write("draft.tmp", "");
    scratch.write("sub/.gitignore", "*.log\n");
    scratch.write("sub/keep.rs", "");
    scratch.write("sub/build.log", "");
    scratch.write("sub/draft.tmp", "");
    scratch
}

/// `relative` under the root, with its folders, and nothing there.
fn cleared(scratch: &Scratch, relative: &str) -> std::path::PathBuf {
    let path = scratch.root().join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("folders");
    fs::remove_file(&path).ok();
    path
}

fn link(scratch: &Scratch, relative: &str, target: &Path) {
    symlink(target, cleared(scratch, relative)).expect("link");
}

fn fifo(scratch: &Scratch, relative: &str) {
    let made = Command::new("mkfifo")
        .arg(cleared(scratch, relative))
        .status()
        .expect("mkfifo");
    assert!(made.success());
}

fn oversized(scratch: &Scratch, relative: &str, start: &str) {
    cleared(scratch, relative);
    scratch.write(
        relative,
        &format!("{start}\n{}", "#\n".repeat(OVERSIZED / 2)),
    );
}

/// Lists, walks and watches the project in a child process; fails when it runs out of memory,
/// takes too long or sees anything but the rules that can be read.
///
/// The address space is bounded on Linux only: macOS has no `ulimit -v`. Elsewhere the child
/// still has to finish in time and see only the rules that can be read.
fn check(scratch: &Scratch) {
    let bounded = if cfg!(target_os = "linux") {
        "ulimit -v \"$0\" && exec \"$@\""
    } else {
        "exec \"$@\""
    };
    let mut child = Command::new("sh")
        .args(["-c", bounded, CHILD_ADDRESS_SPACE])
        .arg(std::env::current_exe().expect("test binary"))
        .args([
            "ignore_file_bounds::bounds_child",
            "--exact",
            "--ignored",
            "--test-threads=1",
        ])
        .env(CHILD_ROOT, scratch.root())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("child test");
    let finished = eventually(Duration::from_secs(60), || {
        child.try_wait().expect("child status").is_some()
    });
    if !finished {
        child.kill().expect("child killed");
    }
    let output = child.wait_with_output().expect("child output");
    let shown = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(finished, "the child never finished:\n{shown}");
    assert!(output.status.success(), "the child failed:\n{shown}");
    assert!(
        shown.contains("1 passed"),
        "the child did not run:\n{shown}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_ignore_file_that_links_to_a_device_is_skipped() {
    for file in [".gitignore", ".ignore", ".git/info/exclude"] {
        let scratch = project();
        link(&scratch, file, Path::new("/dev/zero"));
        check(&scratch);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_ignore_file_that_links_to_a_regular_file_is_skipped() {
    let scratch = project();
    let rules = scratch.path().join("rules");
    fs::write(&rules, "keep*\n").expect("rules");
    link(&scratch, ".gitignore", &rules);
    check(&scratch);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_ignore_file_that_is_a_fifo_is_skipped() {
    for file in [".gitignore", ".ignore", ".git/info/exclude"] {
        let scratch = project();
        fifo(&scratch, file);
        check(&scratch);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_oversized_ignore_file_is_skipped() {
    for file in [".gitignore", ".ignore", ".git/info/exclude"] {
        let scratch = project();
        oversized(&scratch, file, "keep*");
        check(&scratch);
    }
}

#[test]
fn a_long_ignore_file_applies() {
    let scratch = project();
    scratch.write(".gitignore", &format!("{}keep*\n", "#\n".repeat(50_000)));

    assert_eq!(listed(&real(), &scratch.root(), ""), ["sub"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_unreadable_ignore_file_above_the_root_is_skipped() {
    let scratch = project();
    symlink("/dev/zero", scratch.path().join(".gitignore")).expect("link");
    check(&scratch);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_git_pointer_file_that_is_no_small_regular_file_is_skipped() {
    let git_dir = |scratch: &Scratch| {
        let git_dir = scratch.path().join("repository");
        fs::create_dir_all(git_dir.join("info")).expect("git dir");
        fs::write(git_dir.join("info/exclude"), "keep*\n").expect("exclude");
        fs::write(git_dir.join("commondir"), ".\n").expect("commondir");
        git_dir
    };

    let scratch = project();
    link(&scratch, ".git", Path::new("/dev/zero"));
    check(&scratch);

    let scratch = project();
    let pointer = scratch.path().join("pointer");
    fs::write(
        &pointer,
        format!("gitdir: {}\n", git_dir(&scratch).display()),
    )
    .expect("pointer");
    link(&scratch, ".git", &pointer);
    check(&scratch);

    let scratch = project();
    fifo(&scratch, ".git");
    check(&scratch);

    let scratch = project();
    let start = format!("gitdir: {}", git_dir(&scratch).display());
    oversized(&scratch, ".git", &start);
    check(&scratch);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_commondir_file_that_is_no_small_regular_file_is_skipped() {
    let worktree = || {
        let scratch = project();
        scratch.write(".git", "gitdir: ../repository/worktrees/feature\n");
        let git_dir = scratch.path().join("repository/worktrees/feature");
        fs::create_dir_all(&git_dir).expect("git dir");
        let info = scratch.path().join("repository/info");
        fs::create_dir_all(&info).expect("info");
        fs::write(info.join("exclude"), "keep*\n").expect("exclude");
        (scratch, git_dir.join("commondir"))
    };

    let (scratch, commondir) = worktree();
    symlink("/dev/zero", commondir).expect("link");
    check(&scratch);

    let (scratch, commondir) = worktree();
    let made = Command::new("mkfifo")
        .arg(commondir)
        .status()
        .expect("mkfifo");
    assert!(made.success());
    check(&scratch);

    let (scratch, commondir) = worktree();
    fs::write(commondir, format!("../..\n{}", "\n".repeat(OVERSIZED))).expect("commondir");
    check(&scratch);
}

#[test]
#[ignore = "run by this module's tests in a child process with little address space"]
fn bounds_child() {
    let Some(root) = std::env::var_os(CHILD_ROOT) else {
        return;
    };
    let root = Path::new(&root);
    let mut real = real();

    assert_eq!(listed(&real, root, ""), ["sub", "keep.txt"]);
    assert_eq!(listed(&real, root, "sub"), ["keep.rs"]);
    // Again, from the rules already read.
    assert_eq!(listed(&real, root, ""), ["sub", "keep.txt"]);

    let mut found: Vec<String> = real
        .handlers
        .find_files
        .handle(FindFilesQuery {
            root: root.display().to_string(),
            query: "e".to_owned(),
            limit: 0,
            show_hidden: false,
            show_ignored: false,
        })
        .expect("found")
        .into_iter()
        .map(|found| found.relative_path)
        .collect();
    found.sort();
    assert_eq!(found, ["keep.txt", "sub/keep.rs"]);

    real.handlers
        .watch_root
        .handle(WatchRootCommand {
            root: root.display().to_string(),
        })
        .expect("watched");
    expect_change(&mut real, &root.join("sub/keep.rs"));
    // A folder that appears goes through the ignore rules too.
    let fresh = root.join("fresh");
    fs::create_dir(&fresh).expect("new folder");
    changed_paths(&mut real.changes, TIMEOUT, |paths| paths.contains(&fresh));
    expect_change(&mut real, &fresh.join("new.md"));
}

fn listed(real: &Real, root: &Path, path: &str) -> Vec<String> {
    real.handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: root.display().to_string(),
            path: path.to_owned(),
            show_hidden: false,
            show_ignored: false,
        })
        .expect("listed")
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

/// Writes `file` and waits for the watcher to report it.
fn expect_change(real: &mut Real, file: &std::path::PathBuf) {
    fs::write(file, "changed").expect("written");
    let paths = changed_paths(&mut real.changes, TIMEOUT, |paths| paths.contains(file));
    assert!(paths.contains(file), "{paths:?}");
}
