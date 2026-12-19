use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::Duration;
use test_support::unix::symlink;

use test_support::{TIMEOUT, inotify_watches_in, scratch_dir};
use workflows::{UnwatchAllArtifactsCommand, UnwatchArtifactsCommand, WatchArtifactsCommand};

use crate::support::{SDD_PROFILE, add_worktree, module, repo, root_of, wait_for_change, write};

/// The panel's budget is a second; a loaded machine (parallel test binaries) gets the shared
/// generous wait, since a correct watcher only ever makes this wait shorter.
const WITHIN: Duration = TIMEOUT;
const QUIET: Duration = Duration::from_millis(700);

fn watch(root: &str, branch: &str) -> WatchArtifactsCommand {
    WatchArtifactsCommand {
        root: root.to_owned(),
        branch: Some(branch.to_owned()),
        session_name: None,
        feature: None,
        ticket: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_plan_written_and_ticked_in_a_worktree_is_published() {
    let repo = repo(&[(".tack/workflow.toml", SDD_PROFILE)]);
    let worktree = add_worktree(&repo, "ABC-1");
    let root = worktree.display().to_string();
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root, "ABC-1"))
        .expect("watching");

    // `.CHANGELOG` does not exist yet: the agent creates it.
    write(&worktree, ".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n");
    let created = wait_for_change(&mut module.changes, WITHIN, |change| {
        change
            .paths
            .iter()
            .any(|path| path.starts_with(".CHANGELOG"))
    })
    .expect("creation published");
    assert_eq!(created.root, worktree);

    // Now the folder is followed: ticking a task names the file.
    std::thread::sleep(QUIET);
    let mut plan = OpenOptions::new()
        .append(true)
        .open(worktree.join(".CHANGELOG/ABC-1/PLAN.md"))
        .expect("plan");
    writeln!(plan, "- [x] T2").expect("ticked");
    drop(plan);
    wait_for_change(&mut module.changes, WITHIN, |change| {
        change
            .paths
            .contains(&".CHANGELOG/ABC-1/PLAN.md".to_owned())
    })
    .expect("edit published");
}

#[test]
fn a_profile_edit_is_published_and_other_files_are_ignored() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n"),
    ]);
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    repo.write("src/main.rs", "fn main() {}\n");
    repo.write("README.md", "changed\n");
    assert_eq!(wait_for_change(&mut module.changes, QUIET, |_| true), None);

    repo.write(".tack/workflow.toml", format!("{SDD_PROFILE}\n# edited\n"));
    wait_for_change(&mut module.changes, WITHIN, |change| {
        change.paths.contains(&".tack/workflow.toml".to_owned())
    })
    .expect("profile edit published");
}

#[test]
fn a_legacy_profile_alone_is_followed_and_its_edit_published() {
    let repo = repo(&[
        (".aiside/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n"),
    ]);
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    repo.write(
        ".aiside/workflow.toml",
        format!("{SDD_PROFILE}\n# edited\n"),
    );
    wait_for_change(&mut module.changes, WITHIN, |change| {
        change.paths.contains(&".aiside/workflow.toml".to_owned())
    })
    .expect("legacy profile edit published");
}

#[test]
fn after_unwatch_nothing_is_published() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n"),
    ]);
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");
    module
        .handlers
        .unwatch_artifacts
        .handle(UnwatchArtifactsCommand {
            root: root_of(&repo),
        })
        .expect("unwatched");

    repo.write(".CHANGELOG/ABC-1/PLAN.md", "- [x] T1\n");
    assert_eq!(wait_for_change(&mut module.changes, QUIET, |_| true), None);
}

#[test]
fn after_unwatching_all_nothing_is_published() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n"),
    ]);
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    assert_eq!(
        module
            .handlers
            .unwatch_all_artifacts
            .handle(UnwatchAllArtifactsCommand),
        1
    );

    repo.write(".CHANGELOG/ABC-1/PLAN.md", "- [x] T1\n");
    assert_eq!(wait_for_change(&mut module.changes, QUIET, |_| true), None);
}

#[test]
fn artifacts_in_a_git_ignored_folder_are_followed() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".gitignore", ".CHANGELOG/\n"),
    ]);
    write(repo.path(), ".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n");
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    repo.write(".CHANGELOG/ABC-1/PLAN.md", "- [x] T1\n");
    wait_for_change(&mut module.changes, WITHIN, |change| {
        change
            .paths
            .contains(&".CHANGELOG/ABC-1/PLAN.md".to_owned())
    })
    .expect("edit in an ignored folder published");
}

/// More folders than the app follows through links, fewer than it follows of the project's own.
const MANY: usize = 2_300;

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_link_among_the_artifacts_to_a_large_tree_takes_a_bounded_number_of_watches() {
    let large = scratch_dir();
    for n in 0..MANY {
        large.folder(&format!("folder-{n}"));
    }
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [ ] T1\n"),
    ]);
    symlink(large.path(), repo.path().join(".CHANGELOG/escape")).expect("link");
    let mut module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    let held = inotify_watches_in(large.path());
    assert!((1..=2_000).contains(&held), "{held} watches");

    repo.write(".CHANGELOG/ABC-1/PLAN.md", "- [x] T1\n");
    wait_for_change(&mut module.changes, WITHIN, |change| {
        change
            .paths
            .contains(&".CHANGELOG/ABC-1/PLAN.md".to_owned())
    })
    .expect("the project's own plan is followed");
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn every_ticket_folder_of_a_large_project_is_followed() {
    let repo = repo(&[(".tack/workflow.toml", SDD_PROFILE)]);
    let changelog = repo.folder(".CHANGELOG");
    for n in 0..MANY {
        fs::create_dir(changelog.join(format!("ABC-{n}"))).expect("ticket folder");
    }
    let module = module();
    module
        .handlers
        .watch_artifacts
        .handle(watch(&root_of(&repo), "ABC-1"))
        .expect("watching");

    assert_eq!(inotify_watches_in(&changelog), MANY + 1);
}
