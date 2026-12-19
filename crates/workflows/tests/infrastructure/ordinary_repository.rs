//! A large but ordinary SDD repository: hundreds of plans of hundreds of tasks, several worktrees.
//! Nothing is cut: the badge, the panel, its task lists and the plans index give every file, plan
//! and task.

use std::fmt::Write as _;

use workflows::{
    ListArtifactsQuery, ListPlansAcrossWorktreesQuery, ReadPlanProgressQuery, ReadTaskListsQuery,
    TaskListFile,
};

use crate::support::{SDD_PROFILE, add_worktree, module, repo, write};

const PLANS: usize = 300;
const TASKS: usize = 250;
const DONE: usize = 100;
const WORKTREES: usize = 5;

/// A plan whose first `DONE` tasks are done, the next one in progress.
fn plan() -> String {
    let mut text = "# Plan\n\n## Tasks\n".to_owned();
    for n in 0..TASKS {
        let marker = match n {
            n if n < DONE => "x",
            DONE => ">",
            _ => " ",
        };
        writeln!(
            text,
            "- [{marker}] T{n} Change one module, its tests and its docs\n  - Depends on: -"
        )
        .expect("written");
    }
    text
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_large_ordinary_repository_is_never_cut() {
    let plan = plan();
    // Besides the ticket's own artifacts, every plan of the repository as one artifact.
    let profile = format!(
        "{SDD_PROFILE}\n[[artifacts]]\nid = \"all\"\nlabel = \"All\"\nglob = \".CHANGELOG/*/PLAN.md\"\nkind = \"tasks\"\n"
    );
    let mut files = vec![(".tack/workflow.toml".to_owned(), profile.as_str())];
    for n in 0..PLANS {
        files.push((format!(".CHANGELOG/ABC-{n}/PLAN.md"), &plan));
        files.push((format!(".CHANGELOG/ABC-{n}/feature.md"), "# Feature\n"));
        files.push((format!(".CHANGELOG/ABC-{n}/tests.md"), "# Tests\n"));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| (path.as_str(), *text))
        .collect();
    let repo = repo(&files);
    let trees: Vec<_> = (0..WORKTREES)
        .map(|n| {
            let ticket = format!("NEW-{n}");
            let tree = add_worktree(&repo, &ticket);
            write(&tree, &format!(".CHANGELOG/{ticket}/PLAN.md"), &plan);
            tree
        })
        .collect();
    let root = trees[0].display().to_string();
    let handlers = module().handlers;
    let expected = (
        DONE,
        TASKS,
        Some("T100 Change one module, its tests and its docs"),
    );
    let is_whole = |done: u32, total: u32, current: Option<&str>| {
        (done as usize, total as usize, current) == expected
    };

    let badge = handlers
        .read_plan_progress
        .handle(ReadPlanProgressQuery {
            root: root.clone(),
            branch: None,
            session_name: None,
        })
        .expect("read")
        .expect("a plan");
    assert!(is_whole(badge.done, badge.total, badge.current.as_deref()));

    let listing = handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root.clone(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed");
    assert!(!listing.is_cut);
    let all = &listing.artifacts[3];
    // The worktree's own plan is the `plan` artifact's.
    assert_eq!((all.id.as_str(), all.files.len()), ("all", PLANS));
    for file in listing.artifacts[0].files.iter().chain(&all.files) {
        let progress = file.progress.as_ref().expect("progress");
        assert!(is_whole(
            progress.done,
            progress.total,
            progress.current.as_deref()
        ));
    }

    let task_lists = handlers
        .read_task_lists
        .handle(ReadTaskListsQuery {
            root: root.clone(),
            branch: None,
            session_name: None,
            feature: None,
            files: all
                .files
                .iter()
                .map(|file| TaskListFile {
                    artifact_id: "all".to_owned(),
                    path: file.path.clone(),
                })
                .collect(),
            ticket: None,
        })
        .expect("read");
    assert!(!task_lists.is_cut);
    assert_eq!(task_lists.lists.len(), PLANS);
    for list in &task_lists.lists {
        assert!(!list.is_cut);
        assert_eq!(list.tasks.len(), TASKS);
    }

    let index = handlers
        .list_plans_across_worktrees
        .handle(ListPlansAcrossWorktreesQuery { root })
        .expect("listed");
    assert!(!index.is_cut);
    // Each plan is found by both artifacts that cover it.
    assert_eq!(index.plans.len(), 2 * (PLANS + WORKTREES));
    let own = index
        .plans
        .iter()
        .filter(|plan| plan.artifact_id == "plan" && plan.owned);
    assert_eq!(own.count(), WORKTREES, "each worktree's own plan");
}
