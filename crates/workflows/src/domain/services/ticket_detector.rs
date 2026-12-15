//! The rules that find the ticket a working tree is on when the profile's `from_branch` alone
//! does not (TECHNICAL.md §3.5 Workflows, ticket detection). Pure: the caller checks which
//! folders exist and what the branch changed.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::types::feature_folder::FeatureFolder;

/// A ticket-like token anywhere in a branch, in any case (`ABC-123`, `xy-42`): a letter, more
/// letters or digits, a dash and digits, not glued to a letter or digit before it. Compiled once.
#[expect(
    clippy::expect_used,
    reason = "a literal pattern, covered by the tests"
)]
static TICKET_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^A-Z0-9])([A-Z][A-Z0-9]+-[0-9]+)").expect("a valid regex")
});

/// At most this many tokens of a branch are tried (a branch is short; this bounds the
/// folder checks).
const MAX_TOKENS: usize = 4;

/// The ticket folders a branch may be on, in the order to look for them: the profile rule's
/// ticket, then each ticket-like token of the branch as written and in upper case
/// (`someone/abc-123-2` → `abc-123`, `ABC-123`). No repeats.
pub(crate) fn branch_names(branch: Option<&str>, rule_id: Option<&str>) -> Vec<String> {
    let tokens = branch.into_iter().flat_map(|branch| {
        TICKET_TOKEN
            .captures_iter(branch)
            .filter_map(|captures| captures.get(1))
            .take(MAX_TOKENS)
            .flat_map(|token| [token.as_str().to_owned(), token.as_str().to_uppercase()])
    });
    let mut seen = HashSet::new();
    rule_id
        .map(str::to_owned)
        .into_iter()
        .chain(tokens)
        .filter(|name| is_folder_name(name) && seen.insert(name.clone()))
        .collect()
}

/// The ticket folders `paths` (relative, `/`-separated) are in: `<dir>/<name>/…` under one of
/// `dirs`, as `(dir, name)`, in the order first touched, no repeats. A file directly in a
/// `dir` is in no ticket folder.
pub(crate) fn touched_folders(dirs: &[String], paths: &[String]) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for path in paths {
        for dir in dirs {
            let below = if dir.is_empty() {
                Some(path.as_str())
            } else {
                path.strip_prefix(dir.as_str())
                    .and_then(|rest| rest.strip_prefix('/'))
            };
            let Some((name, rest)) = below.and_then(|below| below.split_once('/')) else {
                continue;
            };
            if rest.is_empty() || !is_folder_name(name) {
                continue;
            }
            let folder = (dir.clone(), name.to_owned());
            if seen.insert(folder.clone()) {
                folders.push(folder);
            }
        }
    }
    folders
}

/// Folder names, most recently modified first (ties: the greater name, as feature folders).
pub(crate) fn latest_first(mut folders: Vec<FeatureFolder>) -> Vec<String> {
    folders.sort_by(|a, b| {
        b.modified_ms
            .cmp(&a.modified_ms)
            .then_with(|| b.name.cmp(&a.name))
    });
    let mut seen = HashSet::new();
    folders
        .into_iter()
        .map(|folder| folder.name)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

/// Whether `name` can be a ticket folder: one non-empty path segment, not `.` or `..`.
pub(crate) fn is_folder_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(branch: &str, rule_id: Option<&str>) -> Vec<String> {
        branch_names(Some(branch), rule_id)
    }

    #[test]
    fn a_suffix_after_the_ticket_is_not_part_of_it() {
        assert_eq!(names("ABC-123-2", None), vec!["ABC-123"]);
    }

    #[test]
    fn the_ticket_may_be_anywhere_in_the_branch_and_in_any_case() {
        assert_eq!(names("feature/abc-12-foo", None), vec!["abc-12", "ABC-12"]);
        assert_eq!(names("someone/ABC-1127", None), vec!["ABC-1127"]);
        assert_eq!(names("fix_XY9-4", None), vec!["XY9-4"]);
    }

    #[test]
    fn the_rule_ticket_comes_first_then_every_token() {
        assert_eq!(
            names("ABC-1-and-DEF-22", Some("ABC-1")),
            vec!["ABC-1", "DEF-22"]
        );
        assert_eq!(
            names("release-2024/ABC-7", None),
            vec!["release-2024", "RELEASE-2024", "ABC-7"]
        );
    }

    #[test]
    fn a_branch_without_a_ticket_like_token_has_none() {
        assert!(names("main", None).is_empty());
        assert!(names("m7-workflows", None).is_empty());
        assert!(names("a-1", None).is_empty());
        assert!(names("xabc-12", None) == vec!["xabc-12", "XABC-12"]);
        assert!(names("1abc-12", None).is_empty());
        assert!(branch_names(None, None).is_empty());
    }

    #[test]
    fn touched_folders_are_the_ticket_folders_of_the_paths() {
        let dirs = vec![".CHANGELOG".to_owned()];
        let paths: Vec<String> = [
            "src/main.rs",
            ".CHANGELOG/ABC-2/PLAN.md",
            ".CHANGELOG/README.md",
            ".CHANGELOG/ABC-3/notes/a.md",
            ".CHANGELOG/ABC-2/tests.md",
            ".CHANGELOGS/ABC-4/PLAN.md",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();

        let touched = touched_folders(&dirs, &paths);

        assert_eq!(
            touched,
            vec![
                (".CHANGELOG".to_owned(), "ABC-2".to_owned()),
                (".CHANGELOG".to_owned(), "ABC-3".to_owned()),
            ]
        );
    }

    #[test]
    fn a_root_ticket_dir_takes_the_first_folder() {
        let touched = touched_folders(
            &[String::new()],
            &["ABC-1/PLAN.md".to_owned(), "README.md".to_owned()],
        );
        assert_eq!(touched, vec![(String::new(), "ABC-1".to_owned())]);
    }

    #[test]
    fn the_latest_folder_comes_first() {
        let folder = |name: &str, modified_ms| FeatureFolder {
            name: name.to_owned(),
            modified_ms,
        };
        assert_eq!(
            latest_first(vec![
                folder("ABC-1", 100),
                folder("ABC-3", 300),
                folder("ABC-2", 300),
            ]),
            vec!["ABC-3", "ABC-2", "ABC-1"]
        );
    }

    #[test]
    fn a_folder_name_is_one_plain_segment() {
        assert!(is_folder_name("ABC-1"));
        for bad in ["", ".", "..", "a/b", "a\\b"] {
            assert!(!is_folder_name(bad), "{bad}");
        }
    }
}
