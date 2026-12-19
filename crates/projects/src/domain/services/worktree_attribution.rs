//! Where work happens (TECHNICAL.md §3.5 Project, "Work delegated to a worktree"): the paths an
//! agent's tool calls touch, matched against the worktrees of its project.
//!
//! - A path belongs to the worktree whose folder is the longest prefix of it (a worktree under
//!   `<root>/.claude/worktrees/` wins over the main one that contains it).
//! - Paths are compared lexically, after resolving `.` and `..`; relative paths and paths
//!   outside every worktree count for nothing, and so do paths inside a
//!   `.claude/worktrees/<name>` folder that is not a listed worktree (one about to be created:
//!   not the main worktree's work).
//! - Of several paths, the most recent one (the last) that falls in a worktree decides.
//! - A path in an unlisted `.claude/worktrees/<name>`, or outside every worktree, hints that the
//!   listing is behind (`unlisted_hint`).

use std::path::{Component, Path, PathBuf};

use crate::domain::types::unlisted_worktree_hint::UnlistedWorktreeHint;

/// The folder that holds Claude's worktrees inside a worktree.
const CLAUDE_WORKTREES: [&str; 2] = [".claude", "worktrees"];

/// The worktree `path` is in; `None` outside every one of `worktrees` or inside an unlisted
/// `.claude/worktrees/<name>`.
pub fn containing(path: &Path, worktrees: &[PathBuf]) -> Option<PathBuf> {
    let path = normalized(path)?;
    if unlisted_claude_worktree(&path, worktrees).is_some() {
        return None;
    }
    worktrees
        .iter()
        .filter(|worktree| shared::is_within(&path, worktree))
        .max_by_key(|worktree| worktree.components().count())
        .cloned()
}

/// Why the listing may be behind `paths`: the most recent path in an unlisted
/// `.claude/worktrees/<name>` (preferred: a strong sign), else whether any absolute path is
/// outside every worktree. `None` when every path is in a listed worktree (or relative).
pub fn unlisted_hint(paths: &[PathBuf], worktrees: &[PathBuf]) -> Option<UnlistedWorktreeHint> {
    let normal: Vec<PathBuf> = paths.iter().filter_map(|path| normalized(path)).collect();
    if let Some(candidate) = normal
        .iter()
        .rev()
        .find_map(|path| unlisted_claude_worktree(path, worktrees))
    {
        return Some(UnlistedWorktreeHint::ClaudeWorktree(candidate));
    }
    normal
        .iter()
        .any(|path| {
            !worktrees
                .iter()
                .any(|worktree| shared::is_within(path, worktree))
        })
        .then_some(UnlistedWorktreeHint::OutsideEveryWorktree)
}

/// The worktree of the last of `paths` that is in one; `None` when none is.
pub fn latest(paths: &[PathBuf], worktrees: &[PathBuf]) -> Option<PathBuf> {
    paths
        .iter()
        .rev()
        .find_map(|path| containing(path, worktrees))
}

/// The `<folder>/.claude/worktrees/<name>` folder `path` is inside (the deepest), when it is no
/// listed worktree.
fn unlisted_claude_worktree(path: &Path, worktrees: &[PathBuf]) -> Option<PathBuf> {
    let parts: Vec<Component<'_>> = path.components().collect();
    let candidate = parts
        .windows(3)
        .enumerate()
        .filter(|(_, window)| {
            window[0].as_os_str() == CLAUDE_WORKTREES[0]
                && window[1].as_os_str() == CLAUDE_WORKTREES[1]
        })
        .map(|(at, _)| parts[..at + 3].iter().collect::<PathBuf>())
        .next_back()?;
    (!worktrees.contains(&candidate)).then_some(candidate)
}

/// `path` with `.` and `..` resolved without touching the filesystem; `None` when it is
/// relative or climbs above `/`.
fn normalized(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normal.pop() || normal.as_os_str().is_empty() {
                    return None;
                }
            }
            other => normal.push(other),
        }
    }
    Some(normal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worktrees() -> Vec<PathBuf> {
        vec![
            PathBuf::from("/work/app"),
            PathBuf::from("/work/app/.claude/worktrees/alpha"),
            PathBuf::from("/work/app-beta"),
        ]
    }

    fn of(path: &str) -> Option<PathBuf> {
        containing(Path::new(path), &worktrees())
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_longest_worktree_prefix_wins() {
        assert_eq!(
            of("/work/app/.claude/worktrees/alpha/src/a.rs"),
            Some(PathBuf::from("/work/app/.claude/worktrees/alpha"))
        );
        assert_eq!(of("/work/app/src/a.rs"), Some(PathBuf::from("/work/app")));
        assert_eq!(of("/work/app"), Some(PathBuf::from("/work/app")));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_folder_sharing_a_name_prefix_is_another_folder() {
        assert_eq!(
            of("/work/app-beta/x"),
            Some(PathBuf::from("/work/app-beta"))
        );
        assert_eq!(of("/work/application/x"), None);
    }

    #[test]
    fn paths_outside_every_worktree_or_relative_count_for_nothing() {
        assert_eq!(of("/tmp/scratch.txt"), None);
        assert_eq!(of("src/a.rs"), None);
        assert_eq!(of("/.."), None);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn dot_segments_are_resolved_before_matching() {
        assert_eq!(
            of("/work/app/.claude/worktrees/alpha/../../../src/./a.rs"),
            Some(PathBuf::from("/work/app"))
        );
        assert_eq!(of("/work/app/../elsewhere/x"), None);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_folder_under_claude_worktrees_that_is_not_listed_counts_for_nothing() {
        assert_eq!(of("/work/app/.claude/worktrees/new/src/a.rs"), None);
        assert_eq!(
            of("/work/app/.claude/worktrees/alpha/.claude/worktrees/new/a"),
            None,
            "the deepest one decides"
        );
        assert_eq!(
            of("/work/app/.claude/worktrees"),
            Some(PathBuf::from("/work/app")),
            "the folder that holds them is the main worktree's"
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn an_unlisted_claude_worktree_or_a_path_outside_every_worktree_hints_a_new_listing() {
        let hint = |paths: &[&str]| {
            let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
            unlisted_hint(&paths, &worktrees())
        };
        assert_eq!(
            hint(&[
                "/tmp/out",
                "/work/app/.claude/worktrees/new/x",
                "/work/app/src"
            ]),
            Some(UnlistedWorktreeHint::ClaudeWorktree(PathBuf::from(
                "/work/app/.claude/worktrees/new"
            )))
        );
        assert_eq!(
            hint(&["/work/app/src", "/tmp/out"]),
            Some(UnlistedWorktreeHint::OutsideEveryWorktree)
        );
        assert_eq!(hint(&["/work/app/src", "relative", "/work/app-beta"]), None);
        assert_eq!(hint(&[]), None);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_most_recent_matching_path_decides() {
        let paths = [
            PathBuf::from("/work/app/.claude/worktrees/alpha/a.rs"),
            PathBuf::from("/work/app/b.rs"),
            PathBuf::from("/tmp/ignored"),
        ];
        assert_eq!(
            latest(&paths, &worktrees()),
            Some(PathBuf::from("/work/app"))
        );
        assert_eq!(latest(&[], &worktrees()), None);
    }
}
