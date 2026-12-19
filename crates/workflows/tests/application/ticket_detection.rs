//! Which ticket a working tree is on when its branch is not exactly the ticket (TECHNICAL.md
//! §3.5 Workflows, ticket detection). Synthetic tickets only.

use workflows::{
    ListArtifactsQuery, ReadTaskListsQuery, ResolveSessionWorkflowQuery, TaskListFile,
    WatchArtifactsCommand,
};

use crate::fakes::{Fixture, ROOT, with_profile};

/// What `ResolveSessionWorkflow` says about the ticket.
struct Resolved {
    ticket: Option<String>,
    url: Option<String>,
    ticket_candidates: Vec<String>,
}

fn resolve(fixture: &Fixture, branch: &str, ticket: Option<&str>) -> Resolved {
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
            feature: None,
            ticket: ticket.map(str::to_owned),
        })
        .expect("resolved");
    Resolved {
        url: view.ticket.as_ref().and_then(|ticket| ticket.url.clone()),
        ticket: view.ticket.map(|ticket| ticket.id),
        ticket_candidates: view.ticket_candidates,
    }
}

fn ticket_of(view: &Resolved) -> Option<&str> {
    view.ticket.as_deref()
}

fn plan_path(fixture: &Fixture, branch: &str, ticket: Option<&str>) -> String {
    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
            feature: None,
            ticket: ticket.map(str::to_owned),
        })
        .expect("listed")
        .artifacts;
    artifacts[0].files[0].path.clone()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_branch_with_a_suffix_finds_its_ticket_folder() {
    let fixture = with_profile();
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-123/PLAN.md", "- [ ] T1\n");

    let view = resolve(&fixture, "ABC-123-2", None);

    assert_eq!(ticket_of(&view), Some("ABC-123"));
    assert_eq!(
        view.url.as_deref(),
        Some("https://tracker.example.com/issue/ABC-123")
    );
    assert!(view.ticket_candidates.is_empty());
    assert_eq!(
        plan_path(&fixture, "ABC-123-2", None),
        ".CHANGELOG/ABC-123/PLAN.md"
    );
    assert_eq!(fixture.git.changed_asked(), 0, "found without asking git");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_ticket_may_be_anywhere_in_the_branch_in_any_case() {
    let fixture = with_profile();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-12/PLAN.md", "");
    fixture.files.write(ROOT, ".CHANGELOG/XY-7/PLAN.md", "");

    assert_eq!(
        ticket_of(&resolve(&fixture, "feature/abc-12-foo", None)),
        Some("ABC-12")
    );
    assert_eq!(
        ticket_of(&resolve(&fixture, "someone/XY-7", None)),
        Some("XY-7")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_ticket_like_branch_without_its_folder_is_no_ticket() {
    let fixture = with_profile();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-1/PLAN.md", "");

    let view = resolve(&fixture, "release-2024", None);

    assert_eq!(view.ticket, None);
    assert!(view.ticket_candidates.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_folder_for_the_branch_the_folders_it_changed_are_the_candidates() {
    let fixture = with_profile();
    for folder in ["ABC-2", "ABC-3", "ABC-9"] {
        fixture
            .files
            .write(ROOT, &format!(".CHANGELOG/{folder}/PLAN.md"), "");
    }
    fixture.files.touch(ROOT, ".CHANGELOG/ABC-2", 100);
    fixture.files.touch(ROOT, ".CHANGELOG/ABC-3", 300);
    fixture.files.touch(ROOT, ".CHANGELOG/ABC-9", 900);
    fixture.git.changed(
        ROOT,
        &[
            "src/main.rs",
            ".CHANGELOG/ABC-2/PLAN.md",
            ".CHANGELOG/README.md",
            ".CHANGELOG/ABC-3/notes.md",
        ],
    );

    let view = resolve(&fixture, "topic", None);

    // The most recently modified of the folders it changed (ABC-9 is newer, but untouched).
    assert_eq!(ticket_of(&view), Some("ABC-3"));
    assert_eq!(view.ticket_candidates, vec!["ABC-3", "ABC-2"]);
    assert_eq!(
        view.url.as_deref(),
        Some("https://tracker.example.com/issue/ABC-3")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_changed_folder_fallback_covers_a_suffixed_branch_too() {
    let fixture = with_profile();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-50/PLAN.md", "");
    fixture.git.changed(ROOT, &[".CHANGELOG/ABC-50/PLAN.md"]);

    let view = resolve(&fixture, "ABC-123-2", None);

    assert_eq!(ticket_of(&view), Some("ABC-50"));
    assert_eq!(view.ticket_candidates, vec!["ABC-50"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_changed_folder_that_is_gone_is_no_candidate() {
    let fixture = with_profile();
    fixture.git.changed(ROOT, &[".CHANGELOG/ABC-4/PLAN.md"]);

    let view = resolve(&fixture, "topic", None);

    assert_eq!(view.ticket, None);
    assert!(view.ticket_candidates.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_rule_ticket_stays_when_nothing_else_is_found() {
    let fixture = with_profile();

    let view = resolve(&fixture, "ABC-77", None);

    assert_eq!(ticket_of(&view), Some("ABC-77"));
    assert_eq!(
        plan_path(&fixture, "ABC-77", None),
        ".CHANGELOG/ABC-77/PLAN.md"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_picked_candidate_wins_and_the_candidates_stay() {
    let fixture = with_profile();
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-2/PLAN.md", "- [x] T1\n- [ ] T2\n");
    fixture.files.write(ROOT, ".CHANGELOG/ABC-3/PLAN.md", "");
    fixture.files.touch(ROOT, ".CHANGELOG/ABC-2", 100);
    fixture.files.touch(ROOT, ".CHANGELOG/ABC-3", 300);
    fixture.git.changed(
        ROOT,
        &[".CHANGELOG/ABC-2/PLAN.md", ".CHANGELOG/ABC-3/PLAN.md"],
    );

    let view = resolve(&fixture, "topic", Some("ABC-2"));

    assert_eq!(ticket_of(&view), Some("ABC-2"));
    assert_eq!(view.ticket_candidates, vec!["ABC-3", "ABC-2"]);
    assert_eq!(
        plan_path(&fixture, "topic", Some("ABC-2")),
        ".CHANGELOG/ABC-2/PLAN.md"
    );
    let lists = fixture
        .handlers
        .read_task_lists
        .handle(ReadTaskListsQuery {
            root: ROOT.to_owned(),
            branch: Some("topic".to_owned()),
            session_name: None,
            files: vec![TaskListFile {
                artifact_id: "plan".to_owned(),
                path: ".CHANGELOG/ABC-2/PLAN.md".to_owned(),
            }],
            feature: None,
            ticket: Some("ABC-2".to_owned()),
        })
        .expect("read")
        .lists;
    assert_eq!(lists.len(), 1);
    assert!(lists[0].exists);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_ticket_given_by_the_caller_that_exists_skips_detection() {
    let fixture = with_profile();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-2/PLAN.md", "");
    fixture.git.changed(ROOT, &[".CHANGELOG/ABC-2/PLAN.md"]);

    assert_eq!(
        plan_path(&fixture, "topic", Some("ABC-2")),
        ".CHANGELOG/ABC-2/PLAN.md"
    );
    fixture
        .handlers
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: ROOT.to_owned(),
            branch: Some("topic".to_owned()),
            session_name: None,
            feature: None,
            ticket: Some("ABC-2".to_owned()),
        })
        .expect("watched");

    assert_eq!(fixture.git.changed_asked(), 0);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_picked_ticket_that_is_gone_falls_back_to_detection() {
    let fixture = with_profile();
    fixture.files.write(ROOT, ".CHANGELOG/ABC-12/PLAN.md", "");

    for picked in ["ABC-99", "../etc", ""] {
        let view = resolve(&fixture, "ABC-12-b", Some(picked));
        assert_eq!(ticket_of(&view), Some("ABC-12"), "{picked:?}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_profile_without_ticket_folders_never_asks_git() {
    let fixture = crate::fakes::fixture();
    fixture.source.set(
        ROOT,
        "version = 1\n[workflow]\nname = \"Mine\"\n[[artifacts]]\nid = \"plan\"\npath = \".CHANGELOG/{branch}/PLAN.md\"\nkind = \"tasks\"\n",
    );

    let view = resolve(&fixture, "ABC-1-x", None);

    assert_eq!(view.ticket, None);
    assert_eq!(fixture.git.changed_asked(), 0);
    assert!(fixture.files.folder_checks().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn when_git_fails_the_changed_folders_are_simply_unknown() {
    let fixture = with_profile();
    fixture.git.fail();

    let view = resolve(&fixture, "topic", None);

    assert_eq!(view.ticket, None);
    assert!(view.ticket_candidates.is_empty());
}
