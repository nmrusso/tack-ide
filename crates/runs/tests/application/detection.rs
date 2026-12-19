//! What detection reads of a worktree: each package's manifest once, up to its limits, and one
//! scan at a time. Counted through the port.

use std::fs;
use std::sync::{Arc, Barrier, mpsc};
use std::time::Duration;

use test_support::{TIMEOUT, eventually, logged};

use crate::configurations::{keys, list};
use crate::fakes::{Fixture, WORKTREE, fixture};

fn cargo_package(fixture: &Fixture, dir: &str, name: &str) {
    fixture.sources.put(
        &format!("{dir}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\n"),
    );
    fixture.sources.put(&format!("{dir}/src/main.rs"), "");
}

fn workspace(fixture: &Fixture, members: &[String]) {
    let members: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
    fixture.sources.put(
        "Cargo.toml",
        &format!("[workspace]\nmembers = [{}]\n", members.join(",")),
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_member_is_read_once_however_often_and_however_it_is_named() {
    let fixture = fixture();
    let mut members = vec!["m".to_owned(); 10_000];
    members.extend(["", ".", "./", "./m", "m/", "x/../m", "linked", "*", "./*"].map(str::to_owned));
    workspace(&fixture, &members);
    cargo_package(&fixture, "m", "m");
    fixture.sources.link("linked", "m");

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(keys(&configurations), ["cargo:m/m"]);
    assert_eq!(fixture.sources.times_read("m/Cargo.toml"), 1);
    assert_eq!(fixture.sources.times_read("Cargo.toml"), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_javascript_package_is_read_once_whatever_globs_and_links_reach_it() {
    let fixture = fixture();
    fixture.sources.put(
        "package.json",
        r#"{"workspaces": ["apps/*", "apps/*", "apps/**", "**", "apps/web", "linked"]}"#,
    );
    fixture
        .sources
        .put("apps/web/package.json", r#"{"scripts": {"dev": "x"}}"#);
    fixture.sources.link("linked", "apps/web");

    let configurations = list(&fixture, Some(WORKTREE));

    assert_eq!(keys(&configurations), ["package@apps/web:dev"]);
    assert_eq!(fixture.sources.times_read("apps/web/package.json"), 1);
}

/// Javascript and Cargo packages share the limit; what was found before it is listed, and the
/// log says something was left out.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_thousand_packages_are_read_at_most() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"workspaces": ["packages/*"]}"#);
    for n in 0..600 {
        fixture.sources.put(
            &format!("packages/p{n:03}/package.json"),
            r#"{"scripts": {"dev": "x"}}"#,
        );
        cargo_package(&fixture, &format!("crates/c{n:03}"), &format!("c{n:03}"));
    }
    workspace(&fixture, &["crates/*".to_owned()]);
    fixture.sources.put("Makefile", "serve:\n");

    let (configurations, log) = logged(|| list(&fixture, Some(WORKTREE)));

    let keys = keys(&configurations);
    assert_eq!(keys.len(), 1_001);
    assert_eq!(keys[0], "package@packages/p000:dev");
    assert_eq!(keys[599], "package@packages/p599:dev");
    assert_eq!(keys[600], "cargo:c000/c000");
    assert_eq!(keys[999], "cargo:c399/c399");
    assert_eq!(keys[1_000], "make:serve");
    assert!(
        log.contains("run detection left something out") && log.contains("1000 packages"),
        "{log}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn manifests_are_read_until_their_bytes_add_up() {
    let fixture = fixture();
    workspace(&fixture, &["crates/*".to_owned()]);
    for n in 0..40 {
        let dir = format!("crates/c{n:02}");
        cargo_package(&fixture, &dir, &format!("c{n:02}"));
        fixture.sources.put(
            &format!("{dir}/Cargo.toml"),
            &format!(
                "[package]\nname = \"c{n:02}\"\n#{}\n",
                "x".repeat(1024 * 1024)
            ),
        );
    }

    let (configurations, log) = logged(|| list(&fixture, Some(WORKTREE)));

    assert_eq!(configurations.len(), 16);
    assert!(log.contains("bytes of manifests"), "{log}");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn five_thousand_scripts_are_listed_at_most() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"workspaces": ["packages/*"]}"#);
    let scripts: Vec<String> = (0..600).map(|n| format!("\"s{n:03}\": \"x\"")).collect();
    let manifest = format!("{{\"scripts\": {{{}}}}}", scripts.join(","));
    for n in 0..20 {
        fixture
            .sources
            .put(&format!("packages/p{n:02}/package.json"), &manifest);
    }

    let (configurations, log) = logged(|| list(&fixture, Some(WORKTREE)));

    assert_eq!(configurations.len(), 5_000);
    assert_eq!(configurations[499].key, "package@packages/p00:s499");
    assert_eq!(configurations[500].key, "package@packages/p01:s000");
    assert!(log.contains("scripts or binaries of one manifest"), "{log}");
    assert_eq!(
        fixture.sources.times_read("packages/p10/package.json"),
        0,
        "nothing more could be listed"
    );
}

/// A repository with Cargo and pnpm packages of every ordinary kind.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_realistic_workspace_is_listed_whole_and_in_order() {
    let fixture = fixture();
    let sources = &fixture.sources;
    sources.put(
        "package.json",
        r#"{"name": "shop", "scripts": {"build": "turbo build", "dev": "turbo dev", "prepare": "husky"}}"#,
    );
    sources.put("pnpm-lock.yaml", "");
    sources.put(
        "pnpm-workspace.yaml",
        "packages:\n  - apps/*\n  - packages/**\n  - '!**/fixtures/**'\n  - tools/release\n",
    );
    sources.put(
        "apps/web/package.json",
        r#"{"name": "@shop/web", "scripts": {"dev": "next dev", "test": "vitest", "pretest": "x"}}"#,
    );
    sources.put(
        "packages/ui/package.json",
        r#"{"name": "@shop/ui", "scripts": {"storybook": "storybook dev"}}"#,
    );
    sources.put(
        "packages/ui/icons/package.json",
        r#"{"name": "@shop/icons", "scripts": {"build": "x"}}"#,
    );
    sources.put(
        "packages/ui/fixtures/broken/package.json",
        r#"{"scripts": {"dev": "x"}}"#,
    );
    sources.put(
        "tools/release/package.json",
        r#"{"scripts": {"start": "node ."}}"#,
    );
    sources.put(
        "Cargo.toml",
        "[package]\nname = \"shop\"\n[workspace]\nmembers = [\"tools/xtask\", \"crates/*\", \"./bench/\", \"old\"]\nexclude = [\"old\"]\n",
    );
    sources.put("src/main.rs", "");
    sources.put("src/bin/seed.rs", "");
    sources.put("src/bin/notes.md", "");
    cargo_package(&fixture, "tools/xtask", "xtask");
    cargo_package(&fixture, "crates/api", "shop-api");
    cargo_package(&fixture, "crates/worker", "shop-worker");
    cargo_package(&fixture, "bench", "bench");
    cargo_package(&fixture, "old", "old");
    fixture
        .sources
        .put("crates/core/Cargo.toml", "[package]\nname = \"core\"\n");
    fixture.sources.put("crates/core/src/lib.rs", "");
    fixture
        .sources
        .put("Makefile", ".PHONY: up\nup: deps\ndeps:\n");

    let (configurations, log) = logged(|| list(&fixture, Some(WORKTREE)));

    assert_eq!(
        keys(&configurations),
        [
            "package:dev",
            "package:build",
            "package@apps/web:dev",
            "package@apps/web:test",
            "package@packages/ui:storybook",
            "package@packages/ui/icons:build",
            "package@tools/release:start",
            "cargo:shop/shop",
            "cargo:shop/seed",
            "cargo:xtask/xtask",
            "cargo:shop-api/shop-api",
            "cargo:shop-worker/shop-worker",
            "cargo:bench/bench",
            "make:up",
            "make:deps",
        ]
    );
    assert!(!log.contains("left something out"), "{log}");
}

/// Whether the thread `task` (of `/proc`) sleeps, twice in a row.
fn sleeps(task: &str) -> bool {
    let asleep = || {
        fs::read_to_string(format!("/proc/{task}/stat"))
            .ok()
            .and_then(|stat| Some(stat.rsplit_once(')')?.1.trim_start().starts_with('S')))
            .unwrap_or(false)
    };
    asleep() && {
        std::thread::sleep(Duration::from_millis(20));
        asleep()
    }
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads thread states in /proc, Linux only"
)]
#[test]
fn a_worktree_listed_while_it_is_scanned_is_not_scanned_twice() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"dev": "x"}}"#);
    let gate = Arc::new(Barrier::new(2));
    *fixture.sources.gate.lock().expect("gate") = Some(gate.clone());

    std::thread::scope(|scope| {
        let first = scope.spawn(|| list(&fixture, Some(WORKTREE)));
        gate.wait();
        let (to, task) = mpsc::channel();
        let second = scope.spawn({
            let fixture = &fixture;
            move || {
                let task = fs::read_link("/proc/thread-self").expect("task");
                to.send(task.display().to_string()).expect("sent");
                list(fixture, Some(WORKTREE))
            }
        });
        let task = task.recv().expect("started");
        let waits = eventually(TIMEOUT, || second.is_finished() || sleeps(&task));
        gate.wait();
        assert!(waits, "the second listing neither waits nor ends");
        let first = first.join().expect("first");
        assert_eq!(keys(&first), ["package:dev"]);
        assert_eq!(second.join().expect("second"), first);
    });
    assert_eq!(fixture.sources.times_read("package.json"), 1);

    // Nothing is remembered: the next listing sees the files as they are.
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"start": "x"}}"#);
    assert_eq!(keys(&list(&fixture, Some(WORKTREE))), ["package:start"]);
}
