//! Comments in Rust sources and Cargo manifests explain the code, never the planning history:
//! no scaffolding markers around a block (`--- <milestone> ---` / `--- end ---`), no milestone,
//! task, scenario or review ids, and no pointers into the planning folders. A comment that needs
//! a source points at `docs/TECHNICAL.md`.
//!
//! Only comment lines are read (`//` in Rust, `#` in `Cargo.toml`): test data may still name a
//! branch or a plan folder, and the Workflows module's SDD preset reads `.CHANGELOG/<ticket>/`
//! folders of the user's repositories.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The planning folder of this repository; its sub-folder names are plan slugs.
const PLANNING_DIR: &str = ".CHANGELOG";

/// Folders never scanned besides hidden ones (VCS and tool state, the planning folder itself):
/// build output, dependencies, the UI (TypeScript, checked by its own tests) and test fixtures
/// (recorded data and fake source trees).
const SKIPPED_DIRS: [&str; 4] = ["target", "node_modules", "ui", "fixtures"];

#[derive(Debug, PartialEq, Eq)]
struct Finding {
    line: usize,
    text: String,
    reason: &'static str,
}

/// The comment of `line`, if it is a comment line (`//…` in Rust, `#…` in a manifest).
fn comment_of(line: &str, manifest: bool) -> Option<&str> {
    let trimmed = line.trim_start();
    let marker = if manifest { "#" } else { "//" };
    trimmed.strip_prefix(marker)
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Every word of `text` (letters, digits, `_`, `-` and `.` kept together).
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(is_word_char(c) || c == '-' || c == '.'))
        .map(|word| word.trim_matches(|c: char| c == '-' || c == '.'))
        .filter(|word| !word.is_empty())
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.len() <= 3 && text.chars().all(|c| c.is_ascii_digit())
}

/// A milestone or work-track code: `M` or `W` and up to three digits.
fn is_milestone_code(word: &str) -> bool {
    word.strip_prefix(['M', 'W']).is_some_and(digits)
}

/// A plan slug: `m` or `w`, up to three digits, `-` and a lowercase name.
fn is_plan_slug(word: &str) -> bool {
    word.strip_prefix(['m', 'w'])
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(number, name)| {
            digits(number) && name.starts_with(|c: char| c.is_ascii_lowercase())
        })
}

/// A task id: `T` and up to three digits.
fn is_task_id(word: &str) -> bool {
    word.strip_prefix('T').is_some_and(digits)
}

/// A scenario id (`S`, digits, `.`, digits) or a review finding id (`R`, digits, `-`, digits).
fn is_scenario_or_finding_id(word: &str) -> bool {
    let scenario = word
        .strip_prefix('S')
        .and_then(|rest| rest.split_once('.'))
        .is_some_and(|(a, b)| digits(a) && digits(b));
    let finding = word
        .strip_prefix('R')
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(a, b)| digits(a) && digits(b));
    scenario || finding
}

/// The reason `comment` points at the planning history, if it does. `plans` are the plan
/// slugs (the planning folder's sub-folders).
fn planning_reference(comment: &str, plans: &[String]) -> Option<&'static str> {
    let marker = comment.trim_start_matches(['/', '!', '#', ' ']);
    if let Some(rest) = marker.strip_prefix("--- ") {
        let first = words(rest).next().unwrap_or_default();
        if first == "end" || is_milestone_code(first) || is_plan_slug(first) {
            return Some("scaffolding marker");
        }
    }
    let folder = format!("{PLANNING_DIR}/");
    for (at, _) in comment.match_indices(&folder) {
        let target = words(&comment[at + folder.len()..])
            .next()
            .unwrap_or_default();
        if is_plan_slug(target) || plans.iter().any(|plan| plan == target) {
            return Some("pointer into the planning folder");
        }
    }
    for word in words(comment) {
        if is_milestone_code(word) || is_plan_slug(word) {
            return Some("milestone code");
        }
        if is_task_id(word) || is_scenario_or_finding_id(word) {
            return Some("task, scenario or finding id");
        }
    }
    None
}

fn findings(source: &str, manifest: bool, plans: &[String]) -> Vec<Finding> {
    source
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let comment = comment_of(line, manifest)?;
            planning_reference(comment, plans).map(|reason| Finding {
                line: index + 1,
                text: line.trim().to_owned(),
                reason,
            })
        })
        .collect()
}

fn plan_slugs(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(PLANNING_DIR)) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// Every `*.rs` and `Cargo.toml` under `dir`, hidden folders and `SKIPPED_DIRS` left out.
/// An unreadable folder is an error: it must not pass as a folder without sources.
fn collect_sources(dir: &Path, into: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if !name.starts_with('.') && !SKIPPED_DIRS.contains(&name) {
                collect_sources(&path, into)?;
            }
        } else if name == "Cargo.toml" || path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
    Ok(())
}

// --- the detector ---

fn reasons(comment: &str) -> Option<&'static str> {
    planning_reference(comment, &["integrity-cleanup".to_owned()])
}

#[test]
fn scaffolding_markers_are_found() {
    assert_eq!(
        reasons("# --- m5-changes: Changes module ---"),
        Some("scaffolding marker")
    );
    assert_eq!(
        reasons("# --- end m5-changes ---"),
        Some("scaffolding marker")
    );
    assert_eq!(reasons("// --- M3 status"), Some("scaffolding marker"));
    assert_eq!(reasons("// --- Activity ---"), None);
    assert_eq!(reasons("// --- the old process: shutdown first ---"), None);
}

#[test]
fn milestone_codes_task_and_finding_ids_are_found() {
    assert_eq!(
        reasons("//! Inbox module (M10): everything"),
        Some("milestone code")
    );
    assert_eq!(reasons("/// recorded for W13"), Some("milestone code"));
    assert_eq!(reasons("// see m10-inbox"), Some("milestone code"));
    assert_eq!(
        reasons("// done in T60"),
        Some("task, scenario or finding id")
    );
    assert_eq!(
        reasons("// --- BoundedCommand (S16.1)"),
        Some("task, scenario or finding id")
    );
    assert_eq!(
        reasons("// fixes R3-26"),
        Some("task, scenario or finding id")
    );
}

#[test]
fn pointers_into_the_planning_folder_are_found() {
    let found = Some("pointer into the planning folder");
    assert_eq!(
        reasons("/// spike: `.CHANGELOG/integrity-cleanup/feature.md`"),
        found
    );
    assert_eq!(
        reasons("/// see `.CHANGELOG/m3-activity/feature.md`"),
        found
    );
}

#[test]
fn ordinary_comments_pass() {
    for comment in [
        "/// `.CHANGELOG/<id>/PLAN.md` → the SDD preset",
        "/// A resolved glob (`.CHANGELOG/ABC-1/*.md`).",
        "// Generic over `T`; `W3C` and `m5x` are no codes, nor is `T0x`.",
        "/// Verified on `claude 2.1.346` (TECHNICAL.md §3.5 Inbox).",
        "# Logs.",
    ] {
        assert_eq!(reasons(comment), None, "{comment}");
    }
}

#[test]
fn only_comment_lines_are_read() {
    let rust = "let branch = \"feat/m7-workflows\";\n// M7 here\n";
    let found = findings(rust, false, &[]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
    let manifest = "name = \"m7\"\n# --- end m7-workflows ---\n";
    assert_eq!(findings(manifest, true, &[]).len(), 1);
}

// --- the repository ---

#[test]
fn no_comment_points_at_the_planning_history() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plans = plan_slugs(&root);
    let mut sources = vec![root.join("Cargo.toml")];
    collect_sources(&root.join("crates"), &mut sources).expect("crates/ listed");
    collect_sources(&root.join("apps"), &mut sources).expect("apps/ listed");
    assert!(
        sources.len() > 100,
        "too few sources found: {}",
        sources.len()
    );

    let mut offenders = Vec::new();
    for path in &sources {
        let relative = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let source = fs::read_to_string(path).unwrap_or_else(|error| panic!("{relative}: {error}"));
        let manifest = relative.ends_with("Cargo.toml");
        for finding in findings(&source, manifest, &plans) {
            offenders.push(format!(
                "{relative}:{}: {} — {}",
                finding.line, finding.reason, finding.text
            ));
        }
    }
    assert!(
        offenders.is_empty(),
        "comments that point at the planning history (explain the why, or cite docs/TECHNICAL.md):\n{}",
        offenders.join("\n")
    );
}
