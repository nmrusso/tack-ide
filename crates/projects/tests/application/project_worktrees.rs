//! Listing, watching and creating a project's worktrees, and the last listing other modules
//! read (`KnownProjectWorktrees`).

use std::path::PathBuf;
use std::time::Duration;

use projects::{
    CreateProjectWorktreeCommand, FindContainingWorktreeQuery, KnownProjectWorktreesQuery,
    ListProjectWorktreesQuery, ProjectError, ProjectId, SyncWorktreeWatchesCommand,
    UnwatchAllWorktreesCommand,
};
use test_support::drain;

use crate::fakes::fixture;

const ROOT: &str = "/work/app";

fn list(fixture: &crate::fakes::Fixture, id: &str) -> Vec<(String, Option<String>, bool)> {
    fixture
        .handlers
        .list_project_worktrees
        .handle(ListProjectWorktreesQuery {
            project_id: id.to_owned(),
        })
        .expect("listed")
        .into_iter()
        .map(|worktree| (worktree.path, worktree.branch, worktree.is_main))
        .collect()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_main_worktree_first_with_the_others_and_their_branches() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture
        .git
        .add_outside(ROOT, "/work/app/.claude/worktrees/alpha", "alpha");
    let id = fixture.open_project(ROOT);

    assert_eq!(
        list(&fixture, &id),
        [
            (ROOT.to_owned(), Some("main".to_owned()), true),
            (
                "/work/app/.claude/worktrees/alpha".to_owned(),
                Some("alpha".to_owned()),
                false
            ),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_has_no_worktrees() {
    let fixture = fixture();
    let id = fixture.open_project("/work/notes");

    assert!(list(&fixture, &id).is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_changed_listing_is_published_once() {
    let mut fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);

    list(&fixture, &id);
    list(&fixture, &id);
    fixture.git.add_outside(ROOT, "/work/app-beta", "beta");
    list(&fixture, &id);

    let events = drain(&mut fixture.worktrees_changed);
    let counts: Vec<usize> = events.iter().map(|event| event.worktrees.len()).collect();
    assert_eq!(counts, [1, 2], "first listing, then the added worktree");
    assert_eq!(events[0].project_id.to_string(), id);
}

#[test]
fn unknown_or_malformed_projects_are_refused() {
    let fixture = fixture();
    let unknown = ProjectId::new().to_string();

    let missing = fixture
        .handlers
        .list_project_worktrees
        .handle(ListProjectWorktreesQuery {
            project_id: unknown.clone(),
        });
    let malformed = fixture
        .handlers
        .list_project_worktrees
        .handle(ListProjectWorktreesQuery {
            project_id: "nope".to_owned(),
        });

    assert_eq!(missing, Err(ProjectError::ProjectNotFound(unknown)));
    assert_eq!(malformed, Err(ProjectError::InvalidId("nope".to_owned())));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn syncing_watches_the_open_projects_in_git_and_lists_their_worktrees() {
    let mut fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);
    fixture.open_project("/work/notes");

    fixture
        .handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});

    let id = ProjectId::parse(&id).expect("id");
    assert_eq!(
        fixture.watcher.watching(),
        [(id, PathBuf::from("/work/app/.git"))]
    );
    assert_eq!(drain(&mut fixture.worktrees_changed).len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_change_on_disk_lists_the_worktrees_again_and_publishes_them() {
    let mut fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    fixture
        .handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    drain(&mut fixture.worktrees_changed);

    fixture
        .git
        .add_outside(ROOT, "/work/app/.claude/worktrees/x", "x");
    fixture.watcher.touch(id);

    let events = drain(&mut fixture.worktrees_changed);
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].worktrees[1].path,
        PathBuf::from("/work/app/.claude/worktrees/x")
    );
    let known = fixture
        .handlers
        .known_project_worktrees
        .handle(KnownProjectWorktreesQuery { project_id: id });
    assert_eq!(
        known.len(),
        2,
        "the last listing is what other modules read"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_closed_project_is_no_longer_watched() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);
    let sync = || {
        fixture
            .handlers
            .sync_worktree_watches
            .handle(SyncWorktreeWatchesCommand {});
    };
    sync();

    fixture
        .handlers
        .close_project
        .handle(projects::CloseProjectCommand { project_id: id })
        .expect("closed");
    sync();

    assert!(fixture.watcher.watching().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_closed_while_a_sync_watches_it_is_not_left_watched() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);
    fixture.watcher.hold_watches();

    std::thread::scope(|scope| {
        // Started by the open: it is watching the project (slow) when the project closes.
        let opening = scope.spawn(|| {
            fixture
                .handlers
                .sync_worktree_watches
                .handle(SyncWorktreeWatchesCommand {});
        });
        fixture.watcher.wait_for_a_watch();
        fixture
            .handlers
            .close_project
            .handle(projects::CloseProjectCommand { project_id: id })
            .expect("closed");
        let closing = scope.spawn(|| {
            fixture
                .handlers
                .sync_worktree_watches
                .handle(SyncWorktreeWatchesCommand {});
        });
        std::thread::sleep(Duration::from_millis(100));
        fixture.watcher.release_watches();
        opening.join().expect("synced");
        closing.join().expect("synced");
    });

    assert!(fixture.watcher.watching().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatching_all_stops_watching_every_project() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture.git.repository("/work/other");
    fixture.open_project(ROOT);
    fixture.open_project("/work/other");
    fixture
        .handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    assert_eq!(fixture.watcher.watching().len(), 2);

    let stopped = fixture
        .handlers
        .unwatch_all_worktrees
        .handle(UnwatchAllWorktreesCommand {});

    assert_eq!(stopped, 2);
    assert!(fixture.watcher.watching().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_sync_after_unwatching_all_watches_nothing() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture.git.repository("/work/other");
    fixture.open_project(ROOT);
    fixture
        .handlers
        .unwatch_all_worktrees
        .handle(UnwatchAllWorktreesCommand {});

    // A `ProjectOpened` that arrives after the app stopped watching (it is exiting).
    fixture.open_project("/work/other");
    fixture
        .handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});

    assert!(fixture.watcher.watching().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_worktree_containing_the_most_recent_path_in_one_is_found() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture
        .git
        .add_outside(ROOT, "/work/app/.claude/worktrees/alpha", "alpha");
    fixture.git.add_outside(ROOT, "/work/app-beta", "beta");
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    let find = |paths: &[&str]| {
        fixture
            .handlers
            .find_containing_worktree
            .handle(FindContainingWorktreeQuery {
                project_id: id,
                paths: paths.iter().map(PathBuf::from).collect(),
            })
    };

    assert_eq!(
        find(&["/work/app/.claude/worktrees/alpha/src/a.rs"]),
        Some(PathBuf::from("/work/app/.claude/worktrees/alpha")),
        "the longest worktree prefix wins over the main one"
    );
    assert_eq!(
        find(&["/work/app-beta/x", "/work/app/src", "/etc/hosts"]),
        Some(PathBuf::from("/work/app")),
        "the last path in a worktree decides"
    );
    assert_eq!(
        find(&["/work/app/../app-beta/x"]),
        Some(PathBuf::from("/work/app-beta")),
        "`..` is resolved"
    );
    assert_eq!(find(&["/etc/hosts", "relative/path"]), None);
    assert_eq!(find(&[]), None);
}

#[test]
fn an_unknown_project_contains_no_path() {
    let fixture = fixture();

    let found = fixture
        .handlers
        .find_containing_worktree
        .handle(FindContainingWorktreeQuery {
            project_id: ProjectId::new(),
            paths: vec![PathBuf::from("/work/app/src")],
        });

    assert_eq!(found, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn known_worktrees_are_listed_once_then_read_from_the_last_listing() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    let known = || {
        fixture
            .handlers
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery { project_id: id })
            .len()
    };

    assert_eq!(known(), 1, "listed on first use");
    fixture.git.add_outside(ROOT, "/work/app-beta", "beta");
    assert_eq!(known(), 1, "not listed again until something changes");
    assert!(
        fixture
            .handlers
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery {
                project_id: ProjectId::new()
            })
            .is_empty()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_failed_listing_is_not_retried_for_a_few_seconds() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    let known = || {
        fixture
            .handlers
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery { project_id: id })
            .len()
    };
    let timed_out = ProjectError::Git("`git rev-parse` did not finish within 5000 ms".to_owned());
    fixture.git.fail_with(Some(timed_out.clone()));

    assert_eq!(known(), 0, "git failed");
    let asked = fixture.git.asked();
    assert_eq!(known(), 0);
    assert_eq!(
        fixture
            .handlers
            .list_project_worktrees
            .handle(ListProjectWorktreesQuery {
                project_id: id.to_string(),
            })
            .map(|worktrees| worktrees.len()),
        Err(timed_out),
        "the same failure, without asking git again"
    );
    assert_eq!(fixture.git.asked(), asked, "git is not asked again so soon");

    fixture.git.fail_with(None);
    fixture.clock.advance(Duration::from_secs(4));
    assert_eq!(known(), 0, "still too soon");
    assert_eq!(fixture.git.asked(), asked);
    fixture.clock.advance(Duration::from_secs(1));
    assert_eq!(known(), 1, "asked again once the failure is old");
    assert!(fixture.git.asked() > asked);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creating_a_worktree_lists_again_even_right_after_a_failure() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);
    fixture
        .git
        .fail_with(Some(ProjectError::Git("broken".to_owned())));
    assert!(
        fixture
            .handlers
            .list_project_worktrees
            .handle(ListProjectWorktreesQuery {
                project_id: id.clone(),
            })
            .is_err()
    );
    fixture.git.fail_with(None);

    let created = create(&fixture, &id, "feature-y").expect("created");

    assert_eq!(created.path, "/work/app/.claude/worktrees/feature-y");
}

fn create(
    fixture: &crate::fakes::Fixture,
    id: &str,
    name: &str,
) -> Result<projects::ProjectWorktreeView, ProjectError> {
    fixture
        .handlers
        .create_project_worktree
        .handle(CreateProjectWorktreeCommand {
            project_id: id.to_owned(),
            name: name.to_owned(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creates_a_worktree_under_claude_worktrees_on_a_new_branch() {
    let mut fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);

    let created = create(&fixture, &id, "feature-x").expect("created");

    assert_eq!(created.path, "/work/app/.claude/worktrees/feature-x");
    assert_eq!(created.branch.as_deref(), Some("feature-x"));
    assert!(!created.is_main);
    assert_eq!(
        fixture.git.added(),
        [(
            PathBuf::from(ROOT),
            PathBuf::from("/work/app/.claude/worktrees/feature-x"),
            "feature-x".to_owned()
        )]
    );
    let events = drain(&mut fixture.worktrees_changed);
    assert_eq!(events.last().map(|event| event.worktrees.len()), Some(2));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_invalid_name_creates_nothing() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = fixture.open_project(ROOT);

    let result = create(&fixture, &id, "../escape");

    assert_eq!(
        result,
        Err(ProjectError::InvalidWorktreeName("../escape".to_owned()))
    );
    assert!(fixture.git.added().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_name_taken_by_a_branch_or_a_folder_creates_nothing() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture.git.branch("taken");
    fixture.inspector.directory(
        "/work/app/.claude/worktrees/there",
        "/work/app/.claude/worktrees/there",
    );
    let id = fixture.open_project(ROOT);

    assert_eq!(
        create(&fixture, &id, "taken"),
        Err(ProjectError::WorktreeNameTaken("taken".to_owned()))
    );
    assert_eq!(
        create(&fixture, &id, "there"),
        Err(ProjectError::WorktreeNameTaken("there".to_owned()))
    );
    assert!(fixture.git.added().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktrees_folder_is_refused_before_git_runs() {
    for link in ["/work/app/.claude", "/work/app/.claude/worktrees"] {
        let fixture = fixture();
        fixture.git.repository(ROOT);
        fixture.inspector.link(link);
        // Also when the name is taken behind the link: the link is the reason.
        fixture
            .inspector
            .directory("/work/app/.claude/worktrees/x", "/home/me/skills/x");
        let id = fixture.open_project(ROOT);

        assert_eq!(
            create(&fixture, &id, "x"),
            Err(ProjectError::WorktreesFolderLinked(link.to_owned()))
        );
        assert!(fixture.git.added().is_empty());
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_link_to_nothing_takes_its_name() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    fixture.inspector.link("/work/app/.claude/worktrees/x");
    let id = fixture.open_project(ROOT);

    assert_eq!(
        create(&fixture, &id, "x"),
        Err(ProjectError::WorktreeNameTaken("x".to_owned()))
    );
    assert!(fixture.git.added().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_git_reports_outside_the_project_is_an_error_that_says_where() {
    // Beside the project, with its name as a prefix: not inside.
    for outside in ["/home/me/skills/x", "/work/app-other/x"] {
        let fixture = fixture();
        fixture.git.repository(ROOT);
        *fixture.git.land_next_add_in.lock().expect("lock") = Some(outside.to_owned());
        let id = fixture.open_project(ROOT);

        assert_eq!(
            create(&fixture, &id, "x"),
            Err(ProjectError::WorktreeOutsideProject(outside.to_owned()))
        );
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_cannot_get_a_worktree() {
    let fixture = fixture();
    let id = fixture.open_project("/work/notes");

    assert_eq!(
        create(&fixture, &id, "x"),
        Err(ProjectError::NotAGitRepository("/work/notes".to_owned()))
    );
}

fn find_in(fixture: &crate::fakes::Fixture, id: ProjectId, paths: &[&str]) -> Option<PathBuf> {
    fixture
        .handlers
        .find_containing_worktree
        .handle(FindContainingWorktreeQuery {
            project_id: id,
            paths: paths.iter().map(PathBuf::from).collect(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_an_agent_created_under_claude_worktrees_is_found_before_any_watcher_reports_it() {
    let mut fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    assert_eq!(
        find_in(&fixture, id, &["/work/app/src"]),
        Some(PathBuf::from(ROOT))
    );
    drain(&mut fixture.worktrees_changed);

    // `git worktree add` from the agent's shell: the listing does not have it yet.
    fixture
        .git
        .add_outside(ROOT, "/work/app/.claude/worktrees/ABC-123-2", "ABC-123-2");

    assert_eq!(
        find_in(
            &fixture,
            id,
            &["/work/app/.claude/worktrees/ABC-123-2/src/a.rs"]
        ),
        Some(PathBuf::from("/work/app/.claude/worktrees/ABC-123-2"))
    );
    let events = drain(&mut fixture.worktrees_changed);
    assert_eq!(events.len(), 1, "the new listing is published");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_git_reports_outside_the_project_is_found_once_listed_again() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    assert_eq!(find_in(&fixture, id, &["/work/app-gamma/x"]), None);

    fixture.clock.advance(Duration::from_secs(1));
    fixture.git.add_outside(ROOT, "/work/app-gamma", "gamma");

    assert_eq!(
        find_in(&fixture, id, &["/work/app-gamma/x"]),
        Some(PathBuf::from("/work/app-gamma"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_under_claude_worktrees_that_git_does_not_list_counts_for_nothing() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");

    assert_eq!(
        find_in(&fixture, id, &["/work/app/.claude/worktrees/not-yet/a.rs"]),
        None,
        "not the main worktree: the agent is about to work there"
    );
    assert_eq!(
        find_in(
            &fixture,
            id,
            &["/work/app/src", "/work/app/.claude/worktrees/not-yet/a.rs"]
        ),
        Some(PathBuf::from(ROOT)),
        "an earlier path decides"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unlisted_paths_list_again_at_most_once_a_second() {
    let fixture = fixture();
    fixture.git.repository(ROOT);
    let id = ProjectId::parse(&fixture.open_project(ROOT)).expect("id");
    find_in(&fixture, id, &["/work/app/src"]);
    let asked = fixture.git.asked();

    find_in(&fixture, id, &["/tmp/out"]);
    let once = fixture.git.asked();
    assert!(
        once > asked,
        "listed again for a path outside every worktree"
    );
    find_in(&fixture, id, &["/tmp/out"]);
    find_in(&fixture, id, &["/dev/null"]);
    assert_eq!(fixture.git.asked(), once, "not again within a second");

    find_in(&fixture, id, &["/work/app/.claude/worktrees/x/a"]);
    let for_the_candidate = fixture.git.asked();
    assert!(
        for_the_candidate > once,
        "a new folder under .claude/worktrees has its own turn"
    );
    find_in(&fixture, id, &["/work/app/.claude/worktrees/x/b"]);
    assert_eq!(fixture.git.asked(), for_the_candidate);

    fixture.clock.advance(Duration::from_secs(1));
    find_in(&fixture, id, &["/tmp/out"]);
    assert!(
        fixture.git.asked() > for_the_candidate,
        "asked again after a second"
    );
    find_in(&fixture, id, &["/work/app/src/a.rs"]);
}
