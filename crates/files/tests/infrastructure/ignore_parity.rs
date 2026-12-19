//! The module reads the ignore files itself (bounded) and hands their lines to the `ignore`
//! crate. On ordinary trees the outcome is the one the crate reaches reading them on its own:
//! these tests compare both, entry by entry.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use files::{FileSystem, ListingOptions};
use ignore::WalkBuilder;

use crate::support::{Scratch, no_environment};

/// Nested, anchored, negated and folder-only rules, rules above the root, a nested repository,
/// `.ignore` against `.gitignore`, `info/exclude`, and lines a parser may trip over.
fn tree() -> Scratch {
    let scratch = Scratch::new();
    fs::write(scratch.path().join(".gitignore"), "*.above\n/root/src/up\n").expect("above");
    fs::write(scratch.path().join(".ignore"), "*.outer\n").expect("above");
    scratch.write(
        ".gitignore",
        "\u{feff}*.log\r\n# comment\n\n/build\ntarget/\n!keep.log\n!.shown\ndocs/*.txt\n\
         **/gen/**\n[abc\n\\#hash\ntrail \n!\n{a,b\n*.mix\n",
    );
    scratch.write(".ignore", "!special.log\n*.priv\n");
    scratch.write(".git/info/exclude", "*.excluded\n!b.mix\n");
    scratch.write("src/.gitignore", "*.rs\n!main.rs\n/only\n");
    scratch.write("src/deep/.gitignore", "!lib.rs\n*.log\n");
    scratch.write("src/deep/.ignore", "!odd.priv\n");
    scratch.write("nested/.git/info/exclude", "*.inner\n");
    scratch.write("nested/.gitignore", "!*.log\n");
    scratch.write("target/.gitignore", "!*\n");
    let names = [
        "a.log",
        "keep.log",
        "special.log",
        "x.above",
        "x.outer",
        "x.priv",
        "odd.priv",
        "a.mix",
        "b.mix",
        "x.excluded",
        "x.inner",
        "main.rs",
        "lib.rs",
        "only",
        "up",
        "n.txt",
        "build",
        "#hash",
        "trail",
        "[abc",
        ".hidden",
        ".shown",
        "gen/x",
        "docs/n.txt",
        "target/kept",
    ];
    for folder in [
        "",
        "src/",
        "src/deep/",
        "nested/",
        "nested/in/",
        "plain/a/b/",
    ] {
        for name in names {
            let path = format!("{folder}{name}");
            if !scratch.exists(&path) {
                scratch.write(&path, "");
            }
        }
    }
    // A line that is not UTF-8 is left out; the others apply.
    scratch.write("bytes/kept.one", "");
    scratch.write("bytes/left.two", "");
    fs::write(
        scratch.root().join("bytes/.gitignore"),
        b"caf\xe9\n*.two\n".as_slice(),
    )
    .expect("bytes");
    scratch
}

/// The walk as the crate does it when it reads the ignore files itself.
fn crates_walk(root: &Path, options: ListingOptions) -> WalkBuilder {
    let honor = !options.show_ignored;
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(!options.show_hidden)
        .parents(honor)
        .ignore(honor)
        .git_ignore(honor)
        .git_global(false)
        .git_exclude(honor)
        .require_git(false)
        .filter_entry(|entry| entry.depth() == 0 || entry.file_name() != ".git");
    builder
}

fn file_system() -> std::sync::Arc<dyn FileSystem> {
    files::wiring::file_system_with(no_environment())
}

fn assert_same_walk(root: &Path) {
    for (show_hidden, show_ignored) in [(false, false), (true, false), (false, true), (true, true)]
    {
        let options = ListingOptions {
            show_hidden,
            show_ignored,
        };
        let expected: BTreeSet<PathBuf> = crates_walk(root, options)
            .build()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_some_and(|kind| !kind.is_dir()))
            .map(ignore::DirEntry::into_path)
            .collect();
        let walked: BTreeSet<PathBuf> = file_system()
            .list_files(root, options, usize::MAX)
            .expect("walked")
            .into_iter()
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(walked, expected, "{options:?} in {}", root.display());
    }
}

#[test]
fn a_walk_finds_what_the_crate_finds() {
    let scratch = tree();

    for folder in ["", "src", "src/deep", "nested", "nested/in", "target"] {
        assert_same_walk(&scratch.root().join(folder));
    }
}

#[test]
fn a_root_reached_through_a_link_has_the_rules_of_where_it_leads() {
    let scratch = tree();
    let link = scratch.outside().join("linked");
    test_support::unix::symlink(scratch.root().join("src"), &link).expect("link");

    assert_same_walk(&link);
}

#[test]
fn a_listing_flags_what_the_crate_ignores() {
    let scratch = tree();
    let files = file_system();
    let options = ListingOptions {
        show_hidden: true,
        show_ignored: false,
    };
    // Each folder with the working tree it is in: where its rules are matched from.
    for (tree, folder) in [
        ("", ""),
        ("", "src"),
        ("", "src/deep"),
        ("", "target"),
        ("", "plain/a/b"),
        ("", "plain/a/b/gen"),
        ("nested", "nested"),
        ("nested", "nested/in"),
    ] {
        let tree = scratch.root().join(tree);
        let mut matcher = crates_walk(&tree, options)
            .build_matchers()
            .pop()
            .expect("matcher");
        let folder = scratch.root().join(folder);
        for entry in files.list_directory(&folder).expect("listed") {
            let relative = entry.path.strip_prefix(&tree).expect("inside");
            let expected =
                entry.name == ".git" || matcher.matched(relative, entry.is_directory()).is_ignore();
            assert_eq!(entry.ignored, expected, "{}", entry.path.display());
        }
    }
}

#[test]
fn a_linked_worktree_has_the_excludes_of_its_repository() {
    let scratch = tree();
    fs::remove_dir_all(scratch.root().join(".git")).expect("git dir gone");
    let git_dir = scratch.path().join("repository/.git/worktrees/feature");
    fs::create_dir_all(&git_dir).expect("git dir");
    fs::write(git_dir.join("commondir"), "../..\n").expect("commondir");
    let info = scratch.path().join("repository/.git/info");
    fs::create_dir_all(&info).expect("info");
    fs::write(info.join("exclude"), "n.txt\n").expect("exclude");
    scratch.write(".git", &format!("gitdir: {}\n", git_dir.display()));

    assert_same_walk(&scratch.root());
    let listed = file_system()
        .list_directory(&scratch.root())
        .expect("listed");
    let excluded = listed.iter().find(|entry| entry.name == "n.txt");
    assert!(excluded.expect("listed").ignored);
}
