//! The global git excludes are found through the environment the module is given (`HOME`,
//! `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`), never through the process's own: these tests point it
//! at a fake home, and every other test gives an empty one.

use std::fs;

use files::{FindFilesQuery, ListDirectoryQuery};

use crate::support::{Real, Scratch, real, real_in};

/// A project with one file the fake global excludes match (`*.secret`) and one they do not.
fn project() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("notes.md", "");
    scratch.write("keys.secret", "");
    scratch
}

fn variable(name: &str, value: &std::path::Path) -> (String, String) {
    (name.to_owned(), value.display().to_string())
}

fn visible(real: &Real, scratch: &Scratch) -> Vec<String> {
    real.handlers
        .list_directory
        .handle(ListDirectoryQuery {
            root: scratch.root_str(),
            path: String::new(),
            show_hidden: false,
            show_ignored: false,
        })
        .expect("listed")
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

fn found(real: &Real, scratch: &Scratch) -> Vec<String> {
    real.handlers
        .find_files
        .handle(FindFilesQuery {
            root: scratch.root_str(),
            query: "e".to_owned(),
            limit: 0,
            show_hidden: false,
            show_ignored: false,
        })
        .expect("found")
        .into_iter()
        .map(|found| found.relative_path)
        .collect()
}

#[test]
fn the_excludes_file_named_in_the_home_git_config_applies() {
    let scratch = project();
    let home = scratch.path().join("home");
    fs::create_dir_all(&home).expect("home");
    fs::write(
        home.join(".gitconfig"),
        "[core]\n\texcludesFile = ~/global-ignore\n",
    )
    .expect("gitconfig");
    fs::write(home.join("global-ignore"), "*.secret\n").expect("excludes");
    let real = real_in(vec![variable("HOME", &home)]);

    assert_eq!(visible(&real, &scratch), ["notes.md"]);
    assert_eq!(found(&real, &scratch), ["notes.md"]);
}

#[test]
fn the_default_excludes_file_is_under_xdg_config_home() {
    let scratch = project();
    let xdg = scratch.path().join("xdg");
    fs::create_dir_all(xdg.join("git")).expect("xdg");
    fs::write(xdg.join("git/ignore"), "*.secret\n").expect("excludes");
    let real = real_in(vec![variable("XDG_CONFIG_HOME", &xdg)]);

    assert_eq!(visible(&real, &scratch), ["notes.md"]);
}

#[test]
fn git_config_global_replaces_the_home_config() {
    let scratch = project();
    let home = scratch.path().join("home");
    fs::create_dir_all(&home).expect("home");
    fs::write(home.join(".gitconfig"), "[core]\nexcludesfile = /nowhere\n").expect("gitconfig");
    let config = scratch.path().join("global.gitconfig");
    let excludes = scratch.path().join("excludes");
    fs::write(
        &config,
        format!("[core]\n  excludesfile = \"{}\"\n", excludes.display()),
    )
    .expect("config");
    fs::write(&excludes, "*.secret\n").expect("excludes");
    let real = real_in(vec![
        variable("HOME", &home),
        variable("GIT_CONFIG_GLOBAL", &config),
    ]);

    assert_eq!(visible(&real, &scratch), ["notes.md"]);
}

#[test]
fn without_a_home_in_the_environment_no_global_excludes_apply() {
    let scratch = project();

    assert_eq!(visible(&real(), &scratch), ["keys.secret", "notes.md"]);
}

#[test]
fn a_changed_global_excludes_file_applies_to_the_next_listing() {
    let scratch = project();
    let xdg = scratch.path().join("xdg");
    fs::create_dir_all(xdg.join("git")).expect("xdg");
    let real = real_in(vec![variable("XDG_CONFIG_HOME", &xdg)]);
    assert_eq!(visible(&real, &scratch), ["keys.secret", "notes.md"]);

    fs::write(xdg.join("git/ignore"), "*.secret\n").expect("excludes");

    assert_eq!(visible(&real, &scratch), ["notes.md"]);
}
