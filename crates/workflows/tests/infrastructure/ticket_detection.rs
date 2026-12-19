//! Ticket detection against real folders and `git` (TECHNICAL.md §3.5 Workflows, ticket
//! detection). Synthetic tickets only.

use std::fs::{File, FileTimes};
use std::path::Path;
use std::time::{Duration, SystemTime};

use workflows::{ListArtifactsQuery, ResolveSessionWorkflowQuery};

use test_support::git;

use crate::support::{SDD_PROFILE, add_worktree, module, repo, write};

fn resolve(root: &Path) -> ResolveSessionWorkflowQuery {
    ResolveSessionWorkflowQuery {
        root: root.display().to_string(),
        branch: None,
        session_name: None,
        feature: None,
        ticket: None,
    }
}

/// Sets the modification time of `relative` under `root` (a file or a folder).
fn modified_at(root: &Path, relative: &str, secs: u64) {
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    let mut options = File::options();
    options.read(true);
    // Windows changes a file's times only through a handle with `FILE_WRITE_ATTRIBUTES`, and
    // opens a folder only with `FILE_FLAG_BACKUP_SEMANTICS`.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.access_mode(0x0100).custom_flags(0x0200_0000);
    }
    options
        .open(root.join(relative))
        .expect("open")
        .set_times(FileTimes::new().set_modified(time))
        .expect("set mtime");
}

#[test]
fn a_suffixed_branch_finds_its_ticket_folder() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-123/PLAN.md", "- [ ] T1\n"),
    ]);
    let worktree = add_worktree(&repo, "ABC-123-2");
    let module = module();

    let view = module
        .handlers
        .resolve_session_workflow
        .handle(resolve(&worktree))
        .expect("resolved");

    assert_eq!(
        view.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-123")
    );
    assert!(view.ticket_candidates.is_empty());
}

#[test]
fn the_ticket_folders_a_branch_changed_are_the_candidates_committed_or_not() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [x] shipped\n"),
    ]);
    let worktree = add_worktree(&repo, "topic");
    write(&worktree, ".CHANGELOG/ABC-200/PLAN.md", "- [ ] committed\n");
    git(&worktree, &["add", "--all"]);
    git(&worktree, &["commit", "--quiet", "-m", "plan ABC-200"]);
    write(
        &worktree,
        ".CHANGELOG/ABC-300/feature.md",
        "not committed\n",
    );
    write(&worktree, "src/lib.rs", "// not a ticket folder\n");
    // ABC-200 was changed last.
    for (folder, file, secs) in [
        ("ABC-300", "feature.md", 1_000_000),
        ("ABC-200", "PLAN.md", 2_000_000),
    ] {
        modified_at(&worktree, &format!(".CHANGELOG/{folder}/{file}"), secs);
        modified_at(&worktree, &format!(".CHANGELOG/{folder}"), secs);
    }
    let module = module();

    let view = module
        .handlers
        .resolve_session_workflow
        .handle(resolve(&worktree))
        .expect("resolved");

    assert_eq!(view.branch.as_deref(), Some("topic"));
    assert_eq!(
        view.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-200")
    );
    assert_eq!(view.ticket_candidates, vec!["ABC-200", "ABC-300"]);
    let artifacts = module
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: worktree.display().to_string(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: Some("ABC-300".to_owned()),
        })
        .expect("listed")
        .artifacts;
    assert_eq!(artifacts[1].files[0].path, ".CHANGELOG/ABC-300/feature.md");
    assert!(artifacts[1].files[0].exists);
}

#[test]
fn the_default_branch_with_nothing_changed_has_no_ticket() {
    let repo = repo(&[
        (".tack/workflow.toml", SDD_PROFILE),
        (".CHANGELOG/ABC-1/PLAN.md", "- [x] shipped\n"),
    ]);

    let view = module()
        .handlers
        .resolve_session_workflow
        .handle(resolve(repo.path()))
        .expect("resolved");

    assert_eq!(view.branch.as_deref(), Some("main"));
    assert_eq!(view.ticket, None);
    assert!(view.ticket_candidates.is_empty());
}
