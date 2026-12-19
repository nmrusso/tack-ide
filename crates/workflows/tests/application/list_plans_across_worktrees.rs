use test_support::logged;
use workflows::{ListPlansAcrossWorktreesQuery, WorkflowError};

use crate::fakes::{PROFILE, ROOT, fixture, with_profile};

const WT_A: &str = "/repo/.claude/worktrees/ABC-1";
const WT_B: &str = "/repo/.claude/worktrees/ABC-2";

fn query() -> ListPlansAcrossWorktreesQuery {
    ListPlansAcrossWorktreesQuery {
        root: WT_A.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_each_plan_once_from_the_worktree_that_owns_it() {
    let fixture = with_profile();
    fixture.source.set(WT_A, PROFILE);
    fixture.git.worktree(ROOT, Some("main"));
    fixture.git.worktree(WT_A, Some("ABC-1"));
    fixture.git.worktree(WT_B, Some("ABC-2"));
    // main holds an old, finished plan; both worktrees inherited it.
    for root in [ROOT, WT_A, WT_B] {
        fixture
            .files
            .write(root, ".CHANGELOG/OLD-9/PLAN.md", "- [x] done\n");
    }
    // A stale copy of ABC-1's plan in main, the live one in its worktree.
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/PLAN.md", "- [ ] a\n- [ ] b\n");
    fixture
        .files
        .write(WT_A, ".CHANGELOG/ABC-1/PLAN.md", "- [x] a\n- [>] b\n");
    fixture
        .files
        .write(WT_B, ".CHANGELOG/ABC-2/PLAN.md", "- [!] blocked\n");
    // Not a plan: another artifact of the same folder.
    fixture
        .files
        .write(WT_A, ".CHANGELOG/ABC-1/feature.md", "- [ ] not a plan\n");

    let plans = fixture
        .handlers
        .list_plans_across_worktrees
        .handle(query())
        .expect("listed")
        .plans;

    let summary: Vec<_> = plans
        .iter()
        .map(|plan| {
            (
                plan.path.as_str(),
                plan.worktree_path.as_str(),
                plan.owned,
                plan.ticket.as_deref(),
                plan.progress.done,
                plan.progress.total,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (".CHANGELOG/ABC-1/PLAN.md", WT_A, true, Some("ABC-1"), 1, 2),
            (".CHANGELOG/ABC-2/PLAN.md", WT_B, true, Some("ABC-2"), 0, 1),
            (".CHANGELOG/OLD-9/PLAN.md", ROOT, false, Some("OLD-9"), 1, 1),
        ]
    );
    let first = &plans[0];
    assert_eq!(first.artifact_id, "plan");
    assert_eq!(first.label, "Plan");
    assert_eq!(first.branch.as_deref(), Some("ABC-1"));
    assert!(!first.is_main_worktree);
    assert!(plans[2].is_main_worktree);
    assert_eq!(plans[0].progress.current.as_deref(), Some("b"));
    assert_eq!(plans[1].progress.blocked, 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn outside_git_it_lists_the_plans_of_the_root_alone() {
    let fixture = with_profile();
    fixture
        .files
        .write(ROOT, ".CHANGELOG/A-1/PLAN.md", "- [x] one\n");
    let plans = fixture
        .handlers
        .list_plans_across_worktrees
        .handle(ListPlansAcrossWorktreesQuery {
            root: ROOT.to_owned(),
        })
        .expect("listed")
        .plans;
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].worktree_path, ROOT);
    assert!(plans[0].is_main_worktree);
    assert!(!plans[0].owned);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn needs_a_profile() {
    let fixture = fixture();
    assert!(matches!(
        fixture
            .handlers
            .list_plans_across_worktrees
            .handle(ListPlansAcrossWorktreesQuery {
                root: ROOT.to_owned()
            }),
        Err(WorkflowError::NoProfile)
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn when_git_cannot_list_the_worktrees_it_says_why_and_lists_the_root_alone() {
    let fixture = with_profile();
    fixture.git.worktree(ROOT, Some("main"));
    fixture.git.worktree(WT_A, Some("ABC-1"));
    fixture
        .files
        .write(ROOT, ".CHANGELOG/A-1/PLAN.md", "- [x] one\n");
    fixture.git.fail();

    let (plans, log) = logged(|| {
        fixture
            .handlers
            .list_plans_across_worktrees
            .handle(ListPlansAcrossWorktreesQuery {
                root: ROOT.to_owned(),
            })
    });

    let plans = plans.expect("listed anyway").plans;
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].worktree_path, ROOT);
    assert!(plans[0].is_main_worktree);
    assert_eq!(plans[0].branch, None);
    assert_eq!(log.matches("cannot list the worktrees").count(), 1, "{log}");
    assert!(log.contains("git timed out"), "{log}");
}
