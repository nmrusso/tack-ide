use changes::{ChangeStatus, ListWorktreeChangesQuery, Worktree};

use crate::fakes::{change, feature_root, fixture, main_root};
use test_support::{abs, abs_path};

fn overview_of(directory: &str) -> ListWorktreeChangesQuery {
    ListWorktreeChangesQuery {
        directory: directory.to_owned(),
    }
}

#[test]
fn groups_changes_by_worktree_and_flags_files_changed_in_two_or_more() {
    let fixture = fixture();
    let other = abs("/work/app-other");
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    fixture
        .git
        .worktree(other.as_str(), Some("other"), Some("o1"));
    for root in [main_root(), feature_root(), other.as_str()] {
        fixture.git.commit(root, "main", "m1");
    }
    fixture.git.merge_base("h1", "m1", "m0");
    fixture.git.merge_base("o1", "m1", "m0");
    fixture.git.uncommitted(
        main_root(),
        vec![change(ChangeStatus::Modified, "README.md", 1, 0)],
    );
    fixture.git.committed(
        "m0",
        "h1",
        vec![change(ChangeStatus::Modified, "src/shared.rs", 4, 2)],
    );
    fixture.git.uncommitted(
        other.as_str(),
        vec![
            change(ChangeStatus::Modified, "src/shared.rs", 1, 1),
            change(ChangeStatus::Added, "src/other.rs", 9, 0),
        ],
    );

    let view = fixture
        .handlers
        .list_worktree_changes
        .handle(overview_of(feature_root()))
        .expect("overview");

    assert_eq!(view.repository, crate::fakes::REPO);
    assert_eq!(view.base, "main");
    let roots: Vec<_> = view
        .worktrees
        .iter()
        .map(|w| w.worktree.root.as_str())
        .collect();
    assert_eq!(roots, [main_root(), feature_root(), other.as_str()]);
    assert!(view.worktrees[0].worktree.main);
    let feature = view.worktrees[1].changes.as_ref().expect("checked out");
    assert_eq!(feature.on_branch[0].path, "src/shared.rs");
    assert_eq!(view.at_risk_files.len(), 1);
    assert_eq!(view.at_risk_files[0].path, "src/shared.rs");
    assert_eq!(
        view.at_risk_files[0].worktrees,
        [feature_root(), other.as_str()]
    );
    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(json["atRiskFiles"][0]["path"], "src/shared.rs");
}

#[test]
fn a_worktree_without_its_folder_is_listed_without_changes() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("m1"));
    fixture.git.list_worktree(Worktree {
        root: abs_path("/work/deleted"),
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
        .handle(overview_of(main_root()))
        .expect("overview");

    assert_eq!(view.worktrees.len(), 2);
    assert!(view.worktrees[0].worktree.available);
    assert!(!view.worktrees[1].worktree.available);
    assert!(view.worktrees[1].changes.is_none());
}
