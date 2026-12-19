//! What the followed entries of a root may take (`WatchLimits`): folders reached through links
//! and the root's own, counted by the kernel's watches on them. Small limits, small trees.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use test_support::unix::symlink;

use files::EntryWatcher;
use files::wiring::{WatchLimits, limited_entry_watcher};
use test_support::{TIMEOUT, eventually, inotify_watches_in, inotify_watches_on, logged};

use crate::entry_watcher::{Recorder, subscribe};
use crate::support::{Scratch, WINDOWS};

const LIMITS: WatchLimits = WatchLimits {
    folders: 8,
    depth: 4,
    linked_folders: 5,
    linked_depth: 2,
};

/// Follows `skills` of `scratch`'s root within `limits`.
fn follow(scratch: &Scratch, limits: WatchLimits) -> (Arc<dyn EntryWatcher>, Arc<Recorder>) {
    let watcher = limited_entry_watcher(WINDOWS, limits);
    let (_, heard) = subscribe(watcher.as_ref(), &scratch.root(), &["skills"]);
    (watcher, heard)
}

/// `count` folders directly in `parent` (created too).
fn fill(parent: &Path, count: usize) {
    for n in 0..count {
        fs::create_dir_all(parent.join(format!("folder-{n}"))).expect("folder");
    }
}

fn heard_edit(heard: &Recorder, scratch: &Scratch, path: &str) -> bool {
    scratch.write(path, "edited");
    eventually(TIMEOUT, || heard.saw(path))
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn links_share_a_limit_of_their_own_and_never_take_the_roots_room() {
    let scratch = Scratch::new();
    fill(&scratch.root().join("skills"), 6);
    fill(&scratch.outside(), 20);
    symlink(scratch.outside(), scratch.root().join("skills/a-link")).expect("link");

    let (_watcher, heard) = follow(&scratch, LIMITS);

    assert_eq!(inotify_watches_in(&scratch.outside()), 5);
    assert_eq!(inotify_watches_in(&scratch.root().join("skills")), 7);
    assert!(heard_edit(&heard, &scratch, "skills/folder-5/SKILL.md"));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_link_is_followed_fewer_levels_than_the_roots_own_folders() {
    let scratch = Scratch::new();
    fs::create_dir_all(scratch.root().join("skills/1/2/3/4/5")).expect("own");
    fs::create_dir_all(scratch.outside().join("1/2/3")).expect("linked");
    symlink(scratch.outside(), scratch.root().join("skills/link")).expect("link");

    let (_watcher, _heard) = follow(&scratch, LIMITS);

    assert_eq!(inotify_watches_in(&scratch.root().join("skills")), 4);
    assert_eq!(inotify_watches_in(&scratch.outside()), 2);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn the_roots_own_folders_are_capped_too_and_the_ones_watched_keep_working() {
    let scratch = Scratch::new();
    scratch.write("skills/SKILL.md", "skill");
    fill(&scratch.root().join("skills"), 30);

    let ((_watcher, heard), log) = logged(|| follow(&scratch, LIMITS));

    assert_eq!(
        log.matches("too many folders to follow").count(),
        1,
        "{log}"
    );
    assert_eq!(inotify_watches_in(&scratch.root().join("skills")), 8);
    assert!(heard_edit(&heard, &scratch, "skills/SKILL.md"));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_folder_is_watched_once_however_many_links_lead_to_it() {
    let scratch = Scratch::new();
    scratch.write("skills/own/SKILL.md", "skill");
    let skills = scratch.root().join("skills");
    for name in ["one", "two", "three"] {
        symlink(scratch.outside(), skills.join(name)).expect("link");
    }
    symlink(&skills, skills.join("own/loop")).expect("loop");
    symlink(scratch.root(), skills.join("up")).expect("loop");

    let (_watcher, heard) = follow(&scratch, LIMITS);

    for folder in [
        &scratch.root(),
        &skills,
        &skills.join("own"),
        &scratch.outside(),
    ] {
        assert_eq!(inotify_watches_on(folder), 1, "{}", folder.display());
    }
    assert!(heard_edit(&heard, &scratch, "skills/own/SKILL.md"));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_link_to_a_folder_of_the_same_entry_costs_nothing() {
    let scratch = Scratch::new();
    scratch.write("skills/z/deep/SKILL.md", "skill");
    let skills = scratch.root().join("skills");
    symlink("z", skills.join("a")).expect("link");
    let no_links = WatchLimits {
        linked_folders: 1,
        linked_depth: 1,
        ..LIMITS
    };

    let (_watcher, heard) = follow(&scratch, no_links);

    assert_eq!(inotify_watches_in(&skills), 3);
    assert!(heard_edit(&heard, &scratch, "skills/z/deep/SKILL.md"));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn an_entry_that_is_a_link_to_a_folder_of_the_root_is_one_of_its_own() {
    let scratch = Scratch::new();
    fill(&scratch.root().join("docs/skills"), 7);
    symlink("docs/skills", scratch.root().join("skills")).expect("link");

    let (_watcher, _heard) = follow(&scratch, LIMITS);

    assert_eq!(inotify_watches_in(&scratch.root().join("docs/skills")), 8);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn an_entry_followed_from_two_places_is_heard_at_both() {
    let scratch = Scratch::new();
    scratch.write("docs/a/SKILL.md", "skill");
    symlink("docs", scratch.root().join("skills")).expect("link");
    let watcher = limited_entry_watcher(WINDOWS, LIMITS);
    let (_, docs) = subscribe(watcher.as_ref(), &scratch.root(), &["docs"]);
    let (_, skills) = subscribe(watcher.as_ref(), &scratch.root(), &["skills"]);

    scratch.write("docs/a/SKILL.md", "edited");

    assert!(
        eventually(TIMEOUT, || docs.saw("docs/a/SKILL.md")
            && skills.saw("skills/a/SKILL.md")),
        "docs: {:?}, skills: {:?}",
        docs.paths(),
        skills.paths()
    );
    assert_eq!(inotify_watches_on(&scratch.root().join("docs/a")), 1);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn folders_that_appear_later_are_followed_within_the_same_limits() {
    let scratch = Scratch::new();
    scratch.write("skills/own/SKILL.md", "skill");
    fill(&scratch.outside(), 20);
    let (_watcher, heard) = follow(&scratch, LIMITS);

    symlink(scratch.outside(), scratch.root().join("skills/link")).expect("link");
    fill(&scratch.root().join("skills/many"), 20);
    scratch.write("skills/new/1/2/3/SKILL.md", "skill");
    assert!(
        eventually(TIMEOUT, || {
            inotify_watches_in(&scratch.root().join("skills")) == 8
                && inotify_watches_in(&scratch.outside()) == 5
        }),
        "own: {}, linked: {}",
        inotify_watches_in(&scratch.root().join("skills")),
        inotify_watches_in(&scratch.outside())
    );

    // Still following what it did.
    assert!(heard_edit(&heard, &scratch, "skills/own/SKILL.md"));
    assert_eq!(inotify_watches_in(&scratch.root().join("skills")), 8);
    assert_eq!(inotify_watches_in(&scratch.outside()), 5);
}

#[test]
fn what_a_new_folder_already_holds_is_reported_with_it() {
    let scratch = Scratch::new();
    fs::create_dir(scratch.root().join("skills")).expect("skills");
    let (_watcher, heard) = follow(&scratch, LIMITS);

    scratch.write("skills/new/deep/SKILL.md", "skill");

    assert!(
        eventually(TIMEOUT, || heard.saw("skills/new/deep/SKILL.md")),
        "{:?}",
        heard.paths()
    );
    assert!(heard_edit(&heard, &scratch, "skills/new/deep/other.md"));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_removed_link_gives_its_watches_back() {
    let scratch = Scratch::new();
    fs::create_dir(scratch.root().join("skills")).expect("skills");
    fill(&scratch.outside(), 3);
    let link = scratch.root().join("skills/link");
    symlink(scratch.outside(), &link).expect("link");
    let (_watcher, _heard) = follow(&scratch, LIMITS);
    assert_eq!(inotify_watches_in(&scratch.outside()), 4);

    fs::remove_file(&link).expect("removed");

    assert!(eventually(TIMEOUT, || inotify_watches_in(
        &scratch.outside()
    ) == 0));
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_folder_is_still_followed_through_the_link_that_is_left() {
    let scratch = Scratch::new();
    fs::create_dir(scratch.root().join("skills")).expect("skills");
    fs::create_dir(scratch.outside().join("deep")).expect("deep");
    let links = ["one", "two"].map(|name| scratch.root().join("skills").join(name));
    for link in &links {
        symlink(scratch.outside(), link).expect("link");
    }
    let (_watcher, heard) = follow(&scratch, LIMITS);

    for (gone, left) in [(0, "two"), (1, "one")] {
        fs::remove_file(&links[gone]).expect("removed");
        let removed = format!("skills/{}", ["one", "two"][gone]);
        assert!(eventually(TIMEOUT, || heard.saw(&removed)));
        assert_eq!(inotify_watches_in(&scratch.outside()), 2);
        let edited = format!("skills/{left}/deep/SKILL.md");
        fs::write(scratch.root().join(&edited), "edited").expect("edit");
        assert!(
            eventually(TIMEOUT, || heard.saw(&edited)),
            "{:?}",
            heard.paths()
        );
        symlink(scratch.outside(), &links[gone]).expect("linked again");
        assert!(eventually(TIMEOUT, || inotify_watches_on(
            &scratch.outside()
        ) == 1));
        std::thread::sleep(crate::support::SETTLE);
    }
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_folder_replaced_or_renamed_is_followed_where_it_is_now() {
    let scratch = Scratch::new();
    scratch.write("skills/old/deep/SKILL.md", "skill");
    scratch.write("skills/replaced/SKILL.md", "skill");
    let skills = scratch.root().join("skills");
    let (_watcher, heard) = follow(&scratch, LIMITS);

    fs::rename(skills.join("old"), skills.join("new")).expect("renamed");
    fs::remove_dir_all(skills.join("replaced")).expect("removed");
    fs::create_dir(skills.join("replaced")).expect("created again");
    assert!(
        eventually(TIMEOUT, || heard.saw("skills/new")
            && heard.saw("skills/replaced")),
        "{:?}",
        heard.paths()
    );

    assert!(heard_edit(&heard, &scratch, "skills/new/deep/edited.md"));
    assert!(heard_edit(&heard, &scratch, "skills/replaced/edited.md"));
    assert!(!heard.saw("skills/old/deep/edited.md"));
    assert_eq!(inotify_watches_in(&skills), 4);
}
