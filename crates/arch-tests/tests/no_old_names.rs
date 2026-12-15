//! The app was renamed to Tack IDE (TECHNICAL.md §6.1, Upgrading): its old names stay only where
//! the upgrade needs them (the data migration, the carried-over UI preferences, the legacy
//! workflow profile file, their tests and the upgrade note of the design document) and in the
//! planning history. Anywhere else an old name is one left behind.
//!
//! The files read are git's (tracked, and untracked but not ignored): build output, dependencies
//! and other worktrees are left out, as are binary files. The old names are spelled in parts
//! here, so this file is no hit itself.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Files, and folders (ending in `/`), where the old names belong.
const ALLOWED: [&str; 15] = [
    // The planning history.
    ".CHANGELOG/",
    // A migration applied before the rename: its text never changes, not even a comment.
    "migrations/20261216130000_workflows_create_workflow_profiles.sql",
    // The data migration and its tests.
    "apps/desktop/src-tauri/src/legacy_data.rs",
    "apps/desktop/src-tauri/tests/legacy_data.rs",
    // The UI preferences carried over and their test.
    "apps/desktop/ui/src/shared/adapters/legacyPreferences.ts",
    "apps/desktop/ui/src/shared/adapters/legacyPreferences.test.ts",
    // The legacy workflow profile file and its tests (inline in the two models that watch it).
    "crates/workflows/src/domain/types/profile_file.rs",
    "crates/workflows/src/domain/model/watch_scope.rs",
    "crates/workflows/src/domain/model/workflow_profile.rs",
    "crates/workflows/tests/application/create_workflow_profile.rs",
    "crates/workflows/tests/application/fakes.rs",
    "crates/workflows/tests/application/watch_artifacts.rs",
    "crates/workflows/tests/application/workflow_setup.rs",
    "crates/workflows/tests/infrastructure/profile_files.rs",
    "crates/workflows/tests/infrastructure/watching.rs",
];

/// The design document: old names only in its upgrade note, besides the legacy profile file
/// (named once where the Workflows module reads it).
const DESIGN_DOC: &str = "docs/TECHNICAL.md";

/// How the upgrade note's heading starts; the note ends at the next heading.
const UPGRADE_NOTE: &str = "**Upgrading from ";

/// The old short name: the hook program, the environment variables, the profile folder.
fn old_short_name() -> String {
    ["ai", "side"].concat()
}

/// The old names, lowercase (matching ignores case): the slug in its three spellings (package,
/// crate, display name), the short name and the old bundle identifier's.
fn old_names() -> [String; 5] {
    let words = ["ai", "sessions", "ide"];
    [
        words.join("-"),
        words.join("_"),
        words.join(" "),
        old_short_name(),
        format!("{}s", words.concat()),
    ]
}

/// The legacy workflow profile file, as the design document names it.
fn legacy_profile_file() -> String {
    format!(".{}/workflow.toml", old_short_name())
}

fn names_an_old_name(text: &str) -> bool {
    let text = text.to_lowercase();
    old_names().iter().any(|name| text.contains(name.as_str()))
}

/// The lines (1-based) of `text` that name an old name.
fn hits(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| names_an_old_name(line))
        .map(|(index, line)| (index + 1, line))
        .collect()
}

/// The design document's lines naming an old name outside its upgrade note, the legacy profile
/// file aside.
fn design_doc_hits(text: &str) -> Vec<(usize, &str)> {
    let legacy_profile = legacy_profile_file();
    let mut in_note = false;
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.starts_with(UPGRADE_NOTE) {
            in_note = true;
            continue;
        }
        if in_note && (line.starts_with("**") || line.starts_with('#')) {
            in_note = false;
        }
        if !in_note && names_an_old_name(&line.to_lowercase().replace(&legacy_profile, "")) {
            found.push((index + 1, line));
        }
    }
    found
}

fn is_allowed(path: &str) -> bool {
    ALLOWED.iter().any(|allowed| {
        if allowed.ends_with('/') {
            path.starts_with(allowed)
        } else {
            path == *allowed
        }
    })
}

/// The lines of the file at `path` (relative to the repository root) that name an old name
/// where none belongs.
fn findings<'a>(path: &str, text: &'a str) -> Vec<(usize, &'a str)> {
    if path == DESIGN_DOC {
        design_doc_hits(text)
    } else if is_allowed(path) {
        Vec::new()
    } else {
        hits(text)
    }
}

/// git's files under `root`: tracked, and untracked but not ignored; why git failed, if it did.
fn repository_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let mut files: Vec<String> = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

// --- the detector ---

#[test]
fn every_old_spelling_is_found_whatever_its_case() {
    for name in old_names() {
        let text = format!("first line\nsee {name} here\n");
        assert_eq!(hits(&text), [(2, format!("see {name} here").as_str())]);
        let upper = format!("see {} here", name.to_uppercase());
        assert_eq!(hits(&upper).len(), 1, "{upper}");
    }
    let short = old_short_name().to_uppercase();
    assert_eq!(hits(&format!("export {short}_SESSION_ID=1")).len(), 1);
    assert_eq!(hits(&format!("dev.{}.desktop", old_names()[4])).len(), 1);
}

#[test]
fn the_new_names_and_ordinary_words_pass() {
    let text = "# Tack IDE\n`tack-ide`, `tack_ide_lib`, `tack-hook`, `TACK_SESSION_ID`,\n\
                `.tack/workflow.toml`, `io.github.nmrusso.tack-ide`; put it aside, AI sessions.\n";
    assert_eq!(hits(text), []);
}

#[test]
fn only_the_allowed_files_and_folders_may_name_them() {
    assert!(is_allowed(".CHANGELOG/rename/PLAN.md"));
    assert!(is_allowed("apps/desktop/src-tauri/src/legacy_data.rs"));
    assert!(is_allowed("crates/workflows/tests/application/fakes.rs"));
    assert!(!is_allowed(
        "apps/desktop/src-tauri/src/legacy_data.rs.orig"
    ));
    assert!(!is_allowed("apps/desktop/src-tauri/src/lib.rs"));
    assert!(!is_allowed("docs/.CHANGELOG/x.md"));

    let name = &old_names()[0];
    let text = format!("a\n{name}\n");
    assert_eq!(
        findings("crates/workflows/tests/application/fakes.rs", &text),
        []
    );
    assert_eq!(findings("README.md", &text).len(), 1);
}

#[test]
fn the_design_document_names_them_only_in_its_upgrade_note_and_the_legacy_profile_file() {
    let old = &old_names()[2];
    let profile = legacy_profile_file();
    let text = format!(
        "# Design\n\
         The {old} app.\n\
         Read `{profile}` when `.tack/` is missing.\n\
         **Upgrading from {old}**\n\
         - `{old}` folders move.\n\
         **Settings**\n\
         Still {old} here.\n\
         ## Next\n\
         `{profile}` and {old}.\n"
    );
    let lines: Vec<usize> = design_doc_hits(&text)
        .into_iter()
        .map(|(line, _)| line)
        .collect();
    assert_eq!(lines, [2, 7, 9]);
    assert_eq!(findings(DESIGN_DOC, &text).len(), 3);
}

// --- the repository ---

#[test]
fn the_old_names_are_left_only_where_the_upgrade_needs_them() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = repository_files(&root).expect("git lists the repository's files");
    assert!(files.len() > 100, "too few files found: {}", files.len());

    let mut offenders = Vec::new();
    for path in &files {
        let full = root.join(path);
        let Ok(bytes) = fs::read(&full) else {
            // Deleted but still tracked, or a folder (a nested repository): nothing to read.
            assert!(!full.is_file(), "{path}: unreadable");
            continue;
        };
        if bytes.contains(&0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        for (line, content) in findings(path, &text) {
            offenders.push(format!("{path}:{line}: {}", content.trim()));
        }
    }
    assert!(
        offenders.is_empty(),
        "the app's old name left behind (rename it, or, for what the upgrade needs, extend the \
         allow-list in crates/arch-tests/tests/no_old_names.rs):\n{}",
        offenders.join("\n")
    );
}
