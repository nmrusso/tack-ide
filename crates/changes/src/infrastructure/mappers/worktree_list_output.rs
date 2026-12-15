use std::path::PathBuf;

use crate::domain::model::worktree::Worktree;

/// `git worktree list --porcelain -z`: one record per worktree (`worktree <path>`, `HEAD <id>`,
/// `branch refs/heads/<name>`, `detached`, `bare`, `locked [<reason>]`, `prunable [<reason>]`), records separated by an
/// empty field. The first record is the main worktree.
pub(crate) fn worktrees(output: &[u8]) -> Vec<Worktree> {
    let mut worktrees = Vec::new();
    let mut current: Option<Worktree> = None;
    for field in output.split(|byte| *byte == 0) {
        let field = String::from_utf8_lossy(field);
        if field.is_empty() {
            worktrees.extend(current.take());
            continue;
        }
        let (key, value) = field.split_once(' ').unwrap_or((&field, ""));
        if key == "worktree" {
            worktrees.extend(current.take());
            current = Some(Worktree {
                root: PathBuf::from(value),
                head: None,
                branch: None,
                main: worktrees.is_empty(),
                bare: false,
                locked: false,
                prunable: false,
            });
            continue;
        }
        let Some(worktree) = current.as_mut() else {
            continue;
        };
        match key {
            "HEAD" if !value.bytes().all(|byte| byte == b'0') => {
                worktree.head = Some(value.to_owned());
            }
            "branch" => {
                let name = value.strip_prefix("refs/heads/").unwrap_or(value);
                worktree.branch = Some(name.to_owned());
            }
            "bare" => worktree.bare = true,
            "locked" => worktree.locked = true,
            "prunable" => worktree.prunable = true,
            _ => {}
        }
    }
    worktrees.extend(current);
    worktrees
}
