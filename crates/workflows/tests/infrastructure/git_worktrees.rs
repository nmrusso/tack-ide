use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};
use test_support::unix::PermissionsExt;

use workflows::wiring::WorkflowHandlers;
use workflows::{ListPlansAcrossWorktreesQuery, ResolveSessionWorkflowQuery};

use test_support::{FakeTrustedRoots, TIMEOUT, git, scratch_dir, trusting_everything};

use crate::support::{SDD_PROFILE, add_worktree, module, repo, root_of, write};

fn resolve(root: &str) -> ResolveSessionWorkflowQuery {
    ResolveSessionWorkflowQuery {
        root: root.to_owned(),
        branch: None,
        session_name: None,
        feature: None,
        ticket: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_the_branch_of_the_repo_and_of_each_worktree() {
    let repo = repo(&[(".tack/workflow.toml", SDD_PROFILE)]);
    let worktree = add_worktree(&repo, "ABC-1");
    let module = module();

    let main = module
        .handlers
        .resolve_session_workflow
        .handle(resolve(&root_of(&repo)))
        .expect("main resolved");
    assert_eq!(main.branch.as_deref(), Some("main"));
    assert_eq!(main.ticket, None);

    let linked = module
        .handlers
        .resolve_session_workflow
        .handle(resolve(&worktree.display().to_string()))
        .expect("worktree resolved");
    assert_eq!(linked.branch.as_deref(), Some("ABC-1"));
    assert_eq!(
        linked.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-1")
    );
}

#[test]
fn a_detached_head_has_no_branch() {
    let repo = repo(&[(".tack/workflow.toml", SDD_PROFILE)]);
    git(repo.path(), &["checkout", "--quiet", "--detach"]);
    let view = module()
        .handlers
        .resolve_session_workflow
        .handle(resolve(&root_of(&repo)))
        .expect("resolved");
    assert_eq!(view.branch, None);
}

#[test]
fn outside_git_the_branch_is_unknown() {
    let scratch = scratch_dir();
    scratch.write(".tack/workflow.toml", SDD_PROFILE);
    let view = module()
        .handlers
        .resolve_session_workflow
        .handle(resolve(&root_of(&scratch)))
        .expect("resolved");
    assert_eq!(view.branch, None);
    assert!(view.profile.is_some());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_plans_of_the_repo_and_its_worktrees() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/OLD-1/PLAN.md", "- [x] shipped\n"),
    ]);
    let first = add_worktree(&repo, "ABC-1");
    let second = add_worktree(&repo, "ABC-2");
    write(
        &first,
        ".CHANGELOG/ABC-1/PLAN.md",
        "- [x] T1\n- [>] T2\n- [ ] T3\n",
    );
    write(&second, ".CHANGELOG/ABC-2/PLAN.md", "- [!] T1\n");

    let plans = module()
        .handlers
        .list_plans_across_worktrees
        .handle(ListPlansAcrossWorktreesQuery {
            root: first.display().to_string(),
        })
        .expect("listed")
        .plans;

    let summary: Vec<_> = plans
        .iter()
        .map(|plan| {
            (
                plan.path.clone(),
                plan.worktree_path.clone(),
                plan.branch.clone(),
                plan.owned,
                plan.progress.done,
                plan.progress.total,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                ".CHANGELOG/ABC-1/PLAN.md".to_owned(),
                first.display().to_string(),
                Some("ABC-1".to_owned()),
                true,
                1,
                3
            ),
            (
                ".CHANGELOG/ABC-2/PLAN.md".to_owned(),
                second.display().to_string(),
                Some("ABC-2".to_owned()),
                true,
                0,
                1
            ),
            (
                ".CHANGELOG/OLD-1/PLAN.md".to_owned(),
                root_of(&repo),
                Some("main".to_owned()),
                false,
                1,
                1
            ),
        ]
    );
    assert!(plans[2].is_main_worktree);
    assert_eq!(plans[0].progress.current.as_deref(), Some("T2"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_hanging_git_is_cut_by_the_timeout() {
    let scratch = scratch_dir();
    scratch.write(".tack/workflow.toml", SDD_PROFILE);
    let fake_git = scratch.path().join("bin/git");
    write(scratch.path(), "bin/git", "#!/bin/sh\nexec sleep 30\n");
    fs::set_permissions(&fake_git, fs::Permissions::from_mode(0o755)).expect("executable");
    let handlers = WorkflowHandlers::with_git(
        files::wiring::entry_watcher(),
        &fake_git,
        Duration::from_millis(300),
        trusting_everything(),
    );

    let started = Instant::now();
    let view = handlers
        .resolve_session_workflow
        .handle(resolve(&root_of(&scratch)))
        .expect("resolved without git");
    assert_eq!(view.branch, None);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "took {:?}",
        started.elapsed()
    );
}

/// In a folder that is not trusted, what the branch committed cannot be read when an object is
/// missing from a partial clone: the ticket folders it has not committed still count.
#[test]
fn a_read_that_needs_trust_leaves_the_uncommitted_ticket_folders() {
    let repo = repo(&[(".tack/workflow.toml", SDD_PROFILE)]);
    let root = repo.path();
    let initial = git(root, &["rev-parse", "HEAD:README.md"]);
    git(root, &["checkout", "--quiet", "-b", "topic"]);
    repo.write("README.md", "changed\n");
    git(root, &["commit", "--quiet", "--all", "-m", "topic"]);
    for (key, value) in [
        ("core.repositoryformatversion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.url", "/nonexistent/origin"),
    ] {
        git(root, &["config", key, value]);
    }
    let (folder, name) = initial.split_at(2);
    fs::remove_file(root.join(".git/objects").join(folder).join(name)).expect("object");
    repo.write(".CHANGELOG/ABC-7/PLAN.md", "- [ ] one\n");
    let handlers = WorkflowHandlers::with_git(
        files::wiring::entry_watcher(),
        "git",
        TIMEOUT,
        Arc::new(FakeTrustedRoots::default()),
    );

    let view = handlers
        .resolve_session_workflow
        .handle(resolve(&root_of(&repo)))
        .expect("resolved");

    assert_eq!(
        view.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-7")
    );
}
