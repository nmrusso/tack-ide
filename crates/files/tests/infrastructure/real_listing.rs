use std::fs;
use std::time::{Duration, Instant};
use test_support::unix::symlink;

use files::{FindFilesQuery, ListDirectoryQuery};

use crate::support::{Scratch, real};

fn names(scratch: &Scratch, path: &str, hidden: bool, ignored: bool) -> Vec<String> {
    real()
        .handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: scratch.root_str(),
            path: path.to_owned(),
            show_hidden: hidden,
            show_ignored: ignored,
        })
        .expect("listed")
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

fn project() -> Scratch {
    let scratch = Scratch::new();
    scratch.write(".gitignore", "target/\n*.log\n/build\n");
    scratch.write("src/main.rs", "fn main() {}\n");
    scratch.write("src/debug.log", "log");
    scratch.write("src/build/keep.rs", "");
    scratch.write("target/debug/app", "bin");
    scratch.write("build/out.js", "");
    scratch.write("app.log", "log");
    scratch.write(".env", "KEY=1");
    scratch.write("README.md", "# app");
    scratch
}

#[test]
fn gitignored_and_hidden_entries_are_left_out_by_default_even_without_git() {
    let scratch = project();

    assert_eq!(names(&scratch, "", false, false), ["src", "README.md"]);
}

#[test]
fn the_toggles_show_them_all() {
    let scratch = project();

    assert_eq!(
        names(&scratch, "", true, true),
        [
            "build",
            "src",
            "target",
            ".env",
            ".gitignore",
            "app.log",
            "README.md"
        ]
    );
}

#[test]
fn a_subfolder_honors_the_ignore_rules_of_its_parents() {
    let scratch = project();

    // `*.log` applies below; `/build` is anchored to the root, so `src/build` stays.
    assert_eq!(names(&scratch, "src", false, false), ["build", "main.rs"]);
}

#[test]
fn git_info_exclude_and_the_git_folder() {
    let scratch = project();
    scratch.write(".git/info/exclude", "README.md\n");
    scratch.write(".git/HEAD", "ref: refs/heads/main\n");

    assert_eq!(names(&scratch, "", false, false), ["src"]);
    // `.git` is never listed, whatever the toggles.
    let shown = names(&scratch, "", true, true);
    assert!(!shown.contains(&".git".to_owned()), "{shown:?}");
}

#[test]
fn the_git_file_of_a_linked_worktree_is_never_listed_nor_found() {
    let scratch = project();
    // In a linked worktree `.git` is a file pointing at the repository.
    scratch.write(".git", "gitdir: /elsewhere/.git/worktrees/feature\n");

    let shown = names(&scratch, "", true, true);
    assert!(!shown.contains(&".git".to_owned()), "{shown:?}");

    let found = real()
        .handlers
        .find_files
        .handle(FindFilesQuery {
            root: scratch.root_str(),
            query: "git".to_owned(),
            limit: 0,
            show_hidden: true,
            show_ignored: true,
        })
        .expect("found");
    let relative: Vec<&str> = found.iter().map(|f| f.relative_path.as_str()).collect();
    assert!(!relative.contains(&".git"), "{relative:?}");
    assert!(relative.contains(&".gitignore"), "{relative:?}");
}

#[test]
fn symlinks_are_listed_as_links_typed_by_their_target() {
    let scratch = project();
    symlink(scratch.root().join("src"), scratch.root().join("current")).expect("link");
    symlink(
        scratch.root().join("nowhere"),
        scratch.root().join("broken"),
    )
    .expect("link");

    let entries = real()
        .handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: scratch.root_str(),
            path: String::new(),
            show_hidden: false,
            show_ignored: false,
        })
        .expect("listed");

    let current = entries
        .iter()
        .find(|e| e.name == "current")
        .expect("current");
    assert!(current.symlink);
    assert_eq!(
        serde_json::to_value(current.kind).expect("json"),
        "directory"
    );
    let broken = entries.iter().find(|e| e.name == "broken").expect("broken");
    assert!(broken.symlink);
    assert_eq!(serde_json::to_value(broken.kind).expect("json"), "file");
}

#[test]
fn find_files_skips_ignored_and_hidden_and_ranks_names() {
    let scratch = project();
    scratch.write("src/domain/main_rules.rs", "");
    scratch.write(".github/main.yml", "");
    fs::create_dir_all(scratch.root().join("node_modules/x")).expect("dir");
    scratch.write("node_modules/x/main.rs", "");
    scratch.write(".gitignore", "target/\n*.log\n/build\nnode_modules/\n");

    let found = real()
        .handlers
        .find_files
        .handle(FindFilesQuery {
            root: scratch.root_str(),
            query: "main".to_owned(),
            limit: 0,
            show_hidden: false,
            show_ignored: false,
        })
        .expect("found");

    let relative: Vec<&str> = found.iter().map(|f| f.relative_path.as_str()).collect();
    assert_eq!(relative, ["src/main.rs", "src/domain/main_rules.rs"]);
}

/// The names `handlers` lists at `path` (relative to the scratch root), ignored ones left out.
fn visible(handlers: &files::wiring::FileHandlers, scratch: &Scratch, path: &str) -> Vec<String> {
    handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: scratch.root_str(),
            path: path.to_owned(),
            show_hidden: true,
            show_ignored: false,
        })
        .expect("listed")
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

/// A monorepo's `.gitignore`: compiling its rules is what made each listing cost milliseconds.
const MONOREPO_GITIGNORE: &str = "node_modules/\n.pnpm-store/\ndist/\nbuild/\nout/\ncoverage/\n\
.next/\n.turbo/\n.cache/\n*.log\nnpm-debug.log*\nyarn-error.log*\n*.tsbuildinfo\n.env\n.env.*\n\
!.env.example\n.DS_Store\n*.swp\n*.swo\n.idea/\n.vscode/*\n!.vscode/extensions.json\n*.pem\n\
*.key\ntmp/\ntemp/\n**/generated/**\n**/*.gen.ts\nstorybook-static/\n.terraform/\n*.tfstate\n\
*.tfstate.*\n__pycache__/\n*.py[cod]\n.venv/\ntarget/\n";

#[test]
fn listing_many_sibling_folders_does_not_read_the_parents_rules_again_each_time() {
    let scratch = project();
    scratch.write(".gitignore", MONOREPO_GITIGNORE);
    fs::create_dir_all(scratch.root().join(".git/info")).expect("git dir");
    scratch.write(".git/info/exclude", "*.tmp\n");
    for n in 1..=1500 {
        scratch.write(&format!(".CHANGELOG/ABC-{n}/PLAN.md"), "- [ ] a\n");
        scratch.write(&format!(".CHANGELOG/ABC-{n}/run.log"), "log");
    }
    let real = real();
    let started = Instant::now();

    for n in 1..=1500 {
        assert_eq!(
            visible(&real.handlers, &scratch, &format!(".CHANGELOG/ABC-{n}")),
            ["PLAN.md"]
        );
    }

    // Windows opens every folder of a listing from the drive's root (`FolderHandle`), and its
    // file system is slower at it: a budget of its own, still far under reading the rules again.
    let budget = Duration::from_millis(if cfg!(windows) { 4000 } else { 1500 });
    let took = started.elapsed();
    assert!(took < budget, "listing 1500 folders took {took:?}");
}

#[test]
fn a_changed_gitignore_applies_to_the_next_listing() {
    let scratch = project();
    let real = real();
    assert_eq!(
        visible(&real.handlers, &scratch, "src"),
        ["build", "main.rs"]
    );

    scratch.write(".gitignore", "target/\n");
    assert_eq!(
        visible(&real.handlers, &scratch, "src"),
        ["build", "debug.log", "main.rs"]
    );

    scratch.write("src/.gitignore", "main.rs\n");
    assert_eq!(
        visible(&real.handlers, &scratch, "src"),
        ["build", ".gitignore", "debug.log"]
    );

    fs::remove_file(scratch.root().join("src/.gitignore")).expect("removed");
    assert_eq!(
        visible(&real.handlers, &scratch, "src"),
        ["build", "debug.log", "main.rs"]
    );
}

#[test]
fn a_changed_info_exclude_applies_to_the_next_listing() {
    let scratch = project();
    scratch.write(".git/HEAD", "ref: refs/heads/main\n");
    let real = real();
    assert_eq!(
        visible(&real.handlers, &scratch, "src"),
        ["build", "main.rs"]
    );

    scratch.write(".git/info/exclude", "main.rs\n");
    assert_eq!(visible(&real.handlers, &scratch, "src"), ["build"]);
}

#[test]
fn in_a_git_working_tree_what_is_inside_an_ignored_folder_is_ignored_too() {
    let scratch = project();
    scratch.write(".git/HEAD", "ref: refs/heads/main\n");
    let real = real();

    assert_eq!(
        visible(&real.handlers, &scratch, "target/debug"),
        Vec::<String>::new()
    );
    assert_eq!(names(&scratch, "target", false, true), ["debug"]);
}
