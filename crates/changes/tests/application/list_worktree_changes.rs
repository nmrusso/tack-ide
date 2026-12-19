use std::path::PathBuf;

use changes::{ChangeStatus, ListWorktreeChangesQuery, Worktree};

use crate::fakes::{FEATURE, MAIN, change, fixture};

const OTHER: &str = "/work/app-other";

fn overview_of(directory: &str) -> ListWorktreeChangesQuery {
    ListWorktreeChangesQuery {
        directory: directory.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn groups_changes_by_worktree_and_flags_files_changed_in_two_or_more() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.worktree(OTHER, Some("other"), Some("o1"));
    for root in [MAIN, FEATURE, OTHER] {
        fixture.git.commit(root, "main", "m1");
    }
    fixture.git.merge_base("h1", "m1", "m0");
    fixture.git.merge_base("o1", "m1", "m0");
    fixture.git.uncommitted(
        MAIN,
        vec![change(ChangeStatus::Modified, "README.md", 1, 0)],
    );
    fixture.git.committed(
        "m0",
        "h1",
        vec![change(ChangeStatus::Modified, "src/shared.rs", 4, 2)],
    );
    fixture.git.uncommitted(
        OTHER,
        vec![
            change(ChangeStatus::Modified, "src/shared.rs", 1, 1),
            change(ChangeStatus::Added, "src/other.rs", 9, 0),
        ],
    );

    let view = fixture
        .handlers
        .list_worktree_changes
        .handle(overview_of(FEATURE))
        .expect("overview");

    assert_eq!(view.repository, crate::fakes::REPO);
    assert_eq!(view.base, "main");
    let roots: Vec<_> = view
        .worktrees
        .iter()
        .map(|w| w.worktree.root.as_str())
        .collect();
    assert_eq!(roots, [MAIN, FEATURE, OTHER]);
    assert!(view.worktrees[0].worktree.main);
    let feature = view.worktrees[1].changes.as_ref().expect("checked out");
    assert_eq!(feature.on_branch[0].path, "src/shared.rs");
    assert_eq!(view.at_risk_files.len(), 1);
    assert_eq!(view.at_risk_files[0].path, "src/shared.rs");
    assert_eq!(view.at_risk_files[0].worktrees, [FEATURE, OTHER]);
    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["atRiskFiles"][0]["path"], "src/shared.rs");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_without_its_folder_is_listed_without_changes() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("m1"));
    fixture.git.list_worktree(Worktree {
        root: PathBuf::from("/work/deleted"),
        head: Some("d1".to_owned()),
        branch: Some("old".to_owned()),
        main: false,
        bare: false,
        locked: false,
        prunable: true,
    });

    let view = fixture
        .handlers
        .list_worktree_changes
        .handle(overview_of(MAIN))
        .expect("overview");

    assert_eq!(view.worktrees.len(), 2);
    assert!(view.worktrees[0].worktree.available);
    assert!(!view.worktrees[1].worktree.available);
    assert!(view.worktrees[1].changes.is_none());
}
