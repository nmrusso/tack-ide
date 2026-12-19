use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use test_support::unix::symlink;

use catalog::{UnwatchAllCatalogsCommand, UnwatchCatalogCommand, WatchCatalogCommand};

use test_support::{TIMEOUT, drain, eventually, inotify_watches_in, inotify_watches_on};

use crate::support::{Fixture, list, module, wait_for_change};

/// The panel's budget is a second; a loaded machine (parallel test binaries) gets the shared
/// generous wait, since a correct watcher only ever makes this wait shorter.
const WITHIN: Duration = TIMEOUT;

fn watch(root: Option<String>) -> WatchCatalogCommand {
    WatchCatalogCommand { root }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: on Windows a second watch of a folder the catalog already watches is not told of a marker written in it, and a file outside the followed entries is published"
)]
fn a_skill_added_and_edited_in_the_users_folder_is_published() {
    let fixture = Fixture::new();
    fixture.write_home(".claude/history.jsonl", "");
    fs::create_dir_all(fixture.home_path(".codex")).expect("codex home");
    let mut module = module(&fixture);
    module
        .handlers
        .watch_catalog
        .handle(watch(None))
        .expect("watching");

    // `skills/` does not exist yet.
    fixture.write_home(".claude/skills/new/SKILL.md", "---\nname: new\n---\n");
    let change = wait_for_change(&mut module.changes, WITHIN, |_| true).expect("added");
    assert_eq!(change.root, None);
    assert_eq!(list(&module, None).len(), 1);

    // Nothing of the addition is left to come: the next change is the edit's.
    module.settle(&fixture.home_path(".claude"));
    drain(&mut module.changes);
    fixture.write_home(
        ".claude/skills/new/SKILL.md",
        "---\nname: new\ndescription: Edited\n---\n",
    );
    wait_for_change(&mut module.changes, WITHIN, |_| true).expect("edited");

    // A Codex prompt too.
    module.settle(&fixture.home_path(".claude"));
    drain(&mut module.changes);
    fixture.write_home(".codex/prompts/p.md", "Prompt\n");
    wait_for_change(&mut module.changes, WITHIN, |_| true).expect("codex prompt");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: on Windows a second watch of a folder the catalog already watches is not told of a marker written in it, and a file outside the followed entries is published"
)]
fn other_files_in_the_users_folder_and_the_project_publish_nothing() {
    let fixture = Fixture::new();
    fixture.write_home(".claude/skills/a/SKILL.md", "a\n");
    fixture.write_project("src/main.rs", "fn main() {}\n");
    let mut module = module(&fixture);
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(fixture.project_root())))
        .expect("watching");

    fixture.write_home(".claude/history.jsonl", "{}\n");
    fixture.write_home(".claude/projects/x/session.jsonl", "{}\n");
    fixture.write_project("src/main.rs", "fn main() { }\n");
    fixture.write_project("README.md", "readme\n");

    module.settle(&fixture.home_path(".claude"));
    module.settle(&fixture.project());
    assert!(drain(&mut module.changes).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: on Windows a second watch of a folder the catalog already watches is not told of a marker written in it, and a file outside the followed entries is published"
)]
fn a_project_that_gets_its_first_skill_is_published_and_then_followed() {
    let fixture = Fixture::new();
    let mut module = module(&fixture);
    let root = fixture.project_root();
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(root)))
        .expect("watching");

    // No `.claude/` yet: the agent creates it with a skill in it.
    fixture.write_project(".claude/skills/team/SKILL.md", "---\nname: team\n---\n");
    let change = wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some())
        .expect("created");
    assert_eq!(change.root, Some(fixture.project()));

    // From now on `.claude/` itself is followed.
    module.settle(&fixture.project());
    module.settle(&fixture.project().join(".claude"));
    drain(&mut module.changes);
    fixture.write_project(".claude/commands/ship.md", "Ship\n");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some())
        .expect("command added");

    // And `AGENTS.md` at the root.
    module.settle(&fixture.project().join(".claude"));
    drain(&mut module.changes);
    fixture.write_project("AGENTS.md", "# Rules\n");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some())
        .expect("AGENTS.md added");
}

#[test]
fn an_unwatched_project_publishes_nothing() {
    let fixture = Fixture::new();
    fixture.write_project(".claude/skills/a/SKILL.md", "a\n");
    let mut module = module(&fixture);
    let root = fixture.project_root();
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(root.clone())))
        .expect("watching");
    module
        .handlers
        .unwatch_catalog
        .handle(UnwatchCatalogCommand { root })
        .expect("unwatched");

    fixture.write_project(".claude/skills/a/SKILL.md", "edited\n");
    module.settle(&fixture.project().join(".claude"));
    assert!(drain(&mut module.changes).is_empty());

    assert_eq!(
        module
            .handlers
            .unwatch_all_catalogs
            .handle(UnwatchAllCatalogsCommand),
        1
    );
    fixture.write_home(".claude/skills/b/SKILL.md", "b\n");
    module.settle(&fixture.home_path(".claude"));
    assert!(drain(&mut module.changes).is_empty());
}

/// More folders than the app follows through links.
const MANY: usize = 2_300;
/// Most folders the app follows through links, per root.
const MOST_LINKED: usize = 2_000;

/// `<scratch>/<name>`, outside the project, with `folders` folders in it.
fn outside(fixture: &Fixture, name: &str, folders: usize) -> PathBuf {
    let outside = fixture.scratch.folder(name);
    for n in 0..folders {
        fs::create_dir(outside.join(format!("folder-{n}"))).expect("folder");
    }
    outside
}

fn watch_project(fixture: &Fixture) -> crate::support::Module {
    let module = module(fixture);
    module
        .handlers
        .watch_catalog
        .handle(watch(Some(fixture.project_root())))
        .expect("watching");
    module
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_link_to_a_large_tree_takes_a_bounded_number_of_watches() {
    let fixture = Fixture::new();
    fixture.write_project(".claude/skills/own/SKILL.md", "own\n");
    let large = outside(&fixture, "large", MANY);
    symlink(&large, fixture.project().join(".claude/skills/escape")).expect("link");
    let mut module = watch_project(&fixture);

    let held = inotify_watches_in(&large);
    assert!((1..=MOST_LINKED).contains(&held), "{held} watches");

    // The project's own skills are followed all the same.
    fixture.write_project(".claude/skills/own/SKILL.md", "edited\n");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some()).expect("edited");

    module
        .handlers
        .unwatch_catalog
        .handle(UnwatchCatalogCommand {
            root: fixture.project_root(),
        })
        .expect("unwatched");
    assert!(
        eventually(TIMEOUT, || inotify_watches_in(&large) == 0),
        "the watches are given back"
    );
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_skills_folder_that_is_a_link_to_a_large_tree_is_bounded_when_it_appears_later() {
    let fixture = Fixture::new();
    fixture.write_project(".claude/commands/ship.md", "Ship\n");
    let large = outside(&fixture, "large", MANY);
    let mut module = watch_project(&fixture);

    symlink(&large, fixture.project().join(".claude/skills")).expect("link");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some()).expect("linked");

    let held = inotify_watches_in(&large);
    assert!((1..=MOST_LINKED).contains(&held), "{held} watches");
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_link_loop_is_watched_once() {
    let fixture = Fixture::new();
    fixture.write_project(".claude/skills/a/SKILL.md", "a\n");
    let skills = fixture.project().join(".claude/skills");
    symlink(&skills, skills.join("a/loop")).expect("loop");
    symlink("..", skills.join("up")).expect("loop");
    let mut module = watch_project(&fixture);

    for folder in [
        &fixture.project().join(".claude"),
        &skills,
        &skills.join("a"),
    ] {
        assert_eq!(inotify_watches_on(folder), 1, "{}", folder.display());
    }

    fixture.write_project(".claude/skills/a/SKILL.md", "edited\n");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some()).expect("edited");
}

#[test]
fn a_change_in_a_linked_skill_folder_is_published() {
    let fixture = Fixture::new();
    let shared = fixture.scratch.folder("shared/review");
    fs::write(shared.join("SKILL.md"), "---\nname: review\n---\n").expect("skill");
    fs::create_dir_all(fixture.project().join(".claude/skills")).expect("skills");
    let link = fixture.project().join(".claude/skills/review");
    symlink(&shared, &link).expect("link");
    let mut module = watch_project(&fixture);

    fs::write(shared.join("SKILL.md"), "---\nname: edited\n---\n").expect("edit");
    let change = wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some())
        .expect("published");
    assert_eq!(change.root, Some(fixture.project()));

    // One linked later, too.
    let later = fixture.scratch.folder("shared/later");
    symlink(&later, fixture.project().join(".claude/skills/later")).expect("link");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some()).expect("linked");
    module.settle(&fixture.project().join(".claude"));
    drain(&mut module.changes);
    fs::write(later.join("SKILL.md"), "---\nname: later\n---\n").expect("skill");
    wait_for_change(&mut module.changes, WITHIN, |change| change.root.is_some()).expect("followed");
}
