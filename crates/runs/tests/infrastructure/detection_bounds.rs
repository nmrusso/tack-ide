//! Listing the run configurations of a repository whose Cargo, npm or pnpm manifests are huge,
//! repeated or deeply nested: memory, stack and time stay bounded, and what can be listed is.
//!
//! Each listing runs in a child process with little address space and a deadline: running out
//! of memory or stack, or never ending, fails that child and never the machine.

use std::fmt::Write as _;
use std::fs;
use std::process::{Command, Stdio};
use std::time::Duration;
use test_support::unix::symlink;

use test_support::{ScratchDir, eventually, scratch_dir};

use crate::real_modules::configurations_in;

/// Set only for the child: the root whose configurations it lists.
const CHILD_ROOT: &str = "TACK_RUNS_DETECTION_BOUNDS_TEST_ROOT";
/// The address space the child gets, in KiB (512 MiB; it takes some 250 MiB to start).
const CHILD_ADDRESS_SPACE: &str = "524288";
/// How long the child may take, its start and the modules' included.
const DEADLINE: Duration = Duration::from_secs(40);
/// What the child writes before each key it lists.
const LISTED: &str = "listed ";
/// Just below the largest manifest that is read (1 MiB).
const LARGE: usize = 1_000_000;

/// The keys listed for `root` by a child process; fails when it dies or takes too long.
///
/// The address space is bounded on Linux only: macOS has no `ulimit -v`. Elsewhere the child
/// still has to finish in time.
fn listed(root: &ScratchDir) -> Vec<String> {
    let bounded = if cfg!(target_os = "linux") {
        "ulimit -v \"$0\" && exec \"$@\""
    } else {
        "exec \"$@\""
    };
    // To a file: a pipe nobody reads while waiting would block a child that writes a lot.
    let output = scratch_dir();
    let log = output.path().join("output");
    let to = || Stdio::from(fs::File::options().append(true).open(&log).expect("log"));
    fs::write(&log, "").expect("log");
    let mut child = Command::new("sh")
        .args(["-c", bounded, CHILD_ADDRESS_SPACE])
        .arg(std::env::current_exe().expect("test binary"))
        .args([
            "detection_bounds::listing_child",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_ROOT, root.path())
        // Each thread and arena reserves address space, and there are as many as processors.
        .env("TOKIO_WORKER_THREADS", "2")
        .env("MALLOC_ARENA_MAX", "2")
        .stdout(to())
        .stderr(to())
        .spawn()
        .expect("child test");
    let finished = eventually(DEADLINE, || {
        child.try_wait().expect("child status").is_some()
    });
    if !finished {
        child.kill().expect("child killed");
    }
    let status = child.wait().expect("child status");
    let shown = fs::read_to_string(&log).expect("child output");
    let end: String = shown
        .chars()
        .skip(shown.chars().count().saturating_sub(2_000))
        .collect();
    assert!(finished, "the child never finished:\n{end}");
    assert!(status.success(), "the child failed:\n{end}");
    assert!(end.contains("1 passed"), "the child did not run:\n{end}");
    shown
        .lines()
        .filter_map(|line| Some(line.split_once(LISTED)?.1.to_owned()))
        .collect()
}

#[test]
#[ignore = "run by the other tests, in a child process with little address space"]
fn listing_child() {
    let root = std::env::var_os(CHILD_ROOT).expect("started by another test");
    for configuration in configurations_in(root.as_ref()) {
        println!("{LISTED}{}", configuration.key);
    }
}

/// `count` strings as the items of a JSON or TOML array.
fn array(items: impl Iterator<Item = String>) -> String {
    let mut array = String::new();
    for item in items {
        write!(array, "\"{item}\",").expect("written");
    }
    array.pop();
    format!("[{array}]")
}

fn comment(size: usize) -> String {
    format!("#{}\n", "x".repeat(size))
}

#[test]
fn a_cargo_member_repeated_thousands_of_times_is_one_package() {
    let root = scratch_dir();
    let members = array((0..20_000).map(|_| "m".to_owned()));
    root.write("Cargo.toml", format!("[workspace]\nmembers = {members}\n"));
    root.write(
        "m/Cargo.toml",
        format!("[package]\nname = \"m\"\n{}", comment(LARGE)),
    );
    root.write("m/src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:m/m"]);
}

/// The same folder under thousands of other names: spelled otherwise, and through links.
#[test]
fn a_cargo_member_with_thousands_of_names_is_one_package() {
    let root = scratch_dir();
    let spelled = (0..3_000).map(|n| format!("{}m{}", "./".repeat(n % 50), "/.".repeat(n / 50)));
    let linked = (0..900).map(|n| format!("links/m{n}"));
    root.write(
        "Cargo.toml",
        format!(
            "[workspace]\nmembers = {}\n",
            array(spelled.chain(linked).chain(["links/*".to_owned()]))
        ),
    );
    root.write(
        "m/Cargo.toml",
        format!("[package]\nname = \"m\"\n{}", comment(LARGE)),
    );
    root.write("m/src/main.rs", "");
    let links = root.folder("links");
    for n in 0..900 {
        symlink(root.path().join("m"), links.join(format!("m{n}"))).expect("link");
    }
    // Read last: nothing above took what it needs.
    root.write("links/real/Cargo.toml", "[package]\nname = \"real\"\n");
    root.write("links/real/src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:m/m", "cargo:real/real"]);
}

#[test]
fn empty_cargo_members_do_not_multiply_the_root_manifest() {
    let root = scratch_dir();
    let members = array((0..20_000).map(|_| String::new()));
    root.write(
        "Cargo.toml",
        format!(
            "[package]\nname = \"app\"\n[workspace]\nmembers = {members}\n{}",
            comment(LARGE - 100_000)
        ),
    );
    root.write("src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:app/app"]);
}

#[test]
fn as_many_excluded_cargo_members_as_members_are_filtered_at_once() {
    let root = scratch_dir();
    let names = || (0..40_000).map(|n| format!("m{n}"));
    root.write(
        "Cargo.toml",
        format!(
            "[package]\nname = \"app\"\n[workspace]\nmembers = {}\nexclude = {}\n",
            array(names()),
            array(names().map(|name| format!("{name}x")))
        ),
    );
    root.write("src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:app/app"]);
}

#[test]
fn an_oversized_cargo_package_name_is_not_copied_into_its_binaries() {
    let root = scratch_dir();
    let mut manifest = format!(
        "[package]\nname = \"{}\"\n[workspace]\nmembers = [\"m\"]\n",
        "n".repeat(LARGE / 2)
    );
    for n in 0..15_000 {
        writeln!(manifest, "[[bin]]\nname = \"b{n}\"").expect("written");
    }
    root.write("Cargo.toml", manifest);
    root.write("m/Cargo.toml", "[package]\nname = \"m\"\n");
    root.write("m/src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:m/m"]);
}

#[test]
fn an_oversized_javascript_package_name_is_not_copied_into_its_scripts() {
    let root = scratch_dir();
    let scripts: Vec<String> = (0..30_000).map(|n| format!("\"b{n}\":\"x\"")).collect();
    root.write("package.json", r#"{"workspaces": ["m", "ok"]}"#);
    root.write(
        "m/package.json",
        format!(
            "{{\"name\": \"{}\", \"scripts\": {{{}}}}}",
            "n".repeat(LARGE / 2),
            scripts.join(",")
        ),
    );
    root.write("ok/package.json", r#"{"scripts": {"dev": "x"}}"#);

    assert_eq!(listed(&root), ["package@ok:dev"]);
}

/// Values inside values, in each way a manifest can write them: the rest of the repository is
/// listed.
#[test]
fn deeply_nested_manifests_do_not_overflow_the_stack() {
    let deep = LARGE / 2 - 100;
    let dotted = format!("a{}", ".a".repeat(deep));
    let arrays = format!("{}{}", "[".repeat(deep), "]".repeat(deep));
    let tables = format!("{}1{}", "{a=".repeat(deep / 2), "}".repeat(deep / 2));
    for nested in [
        format!("{dotted} = 1\n"),
        format!("[{dotted}]\n"),
        format!("[[{dotted}]]\n"),
        format!("x = {{{dotted} = 1}}\n"),
        format!("x = {arrays}\n"),
        format!("x = {tables}\n"),
    ] {
        let root = scratch_dir();
        root.write("Cargo.toml", "[workspace]\nmembers = [\"deep\", \"m\"]\n");
        root.write("deep/Cargo.toml", nested);
        root.write("m/Cargo.toml", "[package]\nname = \"m\"\n");
        root.write("m/src/main.rs", "");

        assert_eq!(listed(&root), ["cargo:m/m"]);
    }

    let root = scratch_dir();
    root.write("package.json", r#"{"workspaces": ["deep", "m"]}"#);
    root.write("deep/package.json", format!("{{\"scripts\": {arrays}}}"));
    root.write("m/package.json", r#"{"scripts": {"dev": "x"}}"#);

    assert_eq!(listed(&root), ["package@m:dev"]);
}

/// Declares `glob` and `apps/*`, in `pnpm-workspace.yaml` or `package.json`, over an app.
fn workspace_of(glob: &str, pnpm: bool) -> ScratchDir {
    let root = scratch_dir();
    if pnpm {
        root.write(
            "pnpm-workspace.yaml",
            format!("packages:\n  - '{glob}'\n  - 'apps/*'\n"),
        );
    } else {
        root.write(
            "package.json",
            format!("{{\"workspaces\": [\"{glob}\", \"apps/*\"]}}"),
        );
    }
    root.write("apps/web/package.json", r#"{"scripts": {"dev": "x"}}"#);
    root
}

#[test]
fn tens_of_thousands_of_double_star_segments_do_not_overflow_the_stack() {
    for (segments, pnpm) in [
        (20_000, false),
        (40_000, false),
        (300_000, false),
        (40_000, true),
    ] {
        let root = workspace_of(&format!("{}zz", "**/".repeat(segments)), pnpm);

        assert_eq!(
            listed(&root),
            ["package@apps/web:dev"],
            "{segments} segments, pnpm: {pnpm}"
        );
    }
}

#[test]
fn many_double_star_segments_over_deep_paths_are_matched_at_once() {
    for (glob, pnpm) in [
        // Short enough to be matched, once collapsed.
        (format!("{}zz", "**/".repeat(80)), false),
        (format!("{}zz", "**/".repeat(80)), true),
        (format!("{}zz", "**/".repeat(200)), false),
        (format!("{}zz", "**/".repeat(200)), true),
        // Nothing to collapse.
        (format!("{}zz", "**/?*/".repeat(40)), false),
    ] {
        let root = workspace_of(&glob, pnpm);
        for n in 0..50 {
            root.folder(&format!("d{n}/p/p/p/p/p/p"));
        }

        assert_eq!(listed(&root), ["package@apps/web:dev"], "{glob}");
    }
}

/// Matching one glob against one path costs at most their lengths multiplied, which thousands of
/// globs and folders add up: the search stops, with what it found.
#[test]
fn thousands_of_globs_that_almost_match_thousands_of_folders_end() {
    let root = scratch_dir();
    let globs = (0..4_000).map(|n| format!("**/*{}{n}", "a".repeat(120)));
    root.write(
        "package.json",
        format!(
            "{{\"scripts\": {{\"dev\": \"x\"}}, \"workspaces\": {}}}",
            array(globs)
        ),
    );
    let long = "a".repeat(250);
    for n in 0..2_000 {
        root.folder(&format!("{n}/{long}/{long}"));
    }

    assert_eq!(listed(&root), ["package:dev"]);
}

/// Many packages whose manifests are links to one large file: the bytes read are bounded too.
#[test]
fn many_large_manifests_stop_at_the_total_read() {
    let root = scratch_dir();
    root.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    let shared = root.write(
        "shared.toml",
        format!("[package]\nname = \"m\"\n{}", comment(LARGE)),
    );
    for n in 0..900 {
        symlink(
            &shared,
            root.folder(&format!("crates/c{n}")).join("Cargo.toml"),
        )
        .expect("link");
    }
    root.write("crates/c0/src/main.rs", "");

    assert_eq!(listed(&root), ["cargo:m/m"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn manifests_and_folders_outside_the_root_are_not_read() {
    let outside = scratch_dir();
    outside.write("package.json", r#"{"scripts": {"outside": "x"}}"#);
    outside.write("Cargo.toml", "[package]\nname = \"outside\"\n");
    outside.write("src/main.rs", "");
    outside.write("Makefile", "outside:\n");
    let root = scratch_dir();
    let name = outside.path().file_name().expect("name").to_string_lossy();
    root.write(
        "package.json",
        format!("{{\"workspaces\": [\"linked\", \"file\", \"../{name}\", \"inside\"]}}"),
    );
    root.write(
        "Cargo.toml",
        format!(
            "[workspace]\nmembers = [\"linked\", \"../{name}\", \"{}\", \"inside\"]\n",
            outside.path().display()
        ),
    );
    symlink(outside.path(), root.path().join("linked")).expect("link");
    symlink(
        outside.path().join("package.json"),
        root.folder("file").join("package.json"),
    )
    .expect("link");
    symlink(
        outside.path().join("Makefile"),
        root.path().join("Makefile"),
    )
    .expect("link");
    // A link that stays inside is followed, as before.
    root.write("real/package.json", r#"{"scripts": {"inside": "x"}}"#);
    root.write("real/Cargo.toml", "[package]\nname = \"inside\"\n");
    root.write("real/src/main.rs", "");
    symlink(root.path().join("real"), root.path().join("inside")).expect("link");

    assert_eq!(
        listed(&root),
        ["package@inside:inside", "cargo:inside/inside"]
    );
}
