//! A project's worktree mode: `create` (and `ask` when the user says so) creates the session's
//! worktree first and launches it there; `off` never does.

use std::path::Path;

use projects::WorktreeMode;
use providers::ProviderKindView;
use sessions::{SessionError, WorktreeChoiceView};

use crate::fakes::{Fixture, ROOT, create_command, fixture, output};

fn create(
    fixture: &Fixture,
    name: Option<&str>,
    choice: Option<WorktreeChoiceView>,
) -> Result<sessions::SessionView, SessionError> {
    let mut command = create_command(fixture.project, ProviderKindView::Claude, name);
    command.worktree = choice;
    fixture.handlers.create_session.handle(command, output())
}

fn ask(create: bool, name: Option<&str>) -> WorktreeChoiceView {
    WorktreeChoiceView {
        create,
        name: name.map(str::to_owned),
    }
}

fn launched_in(fixture: &Fixture) -> Vec<String> {
    fixture
        .terminals
        .started()
        .iter()
        .map(|launch| launch.cwd.display().to_string())
        .collect()
}

#[test]
fn off_never_creates_a_worktree() {
    let fixture = fixture();

    let session = create(&fixture, None, Some(ask(true, Some("x")))).expect("created");

    assert_eq!(session.cwd, ROOT);
    assert!(fixture.worktrees.created().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn create_makes_a_worktree_named_from_the_template_and_launches_there() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Create, "wt-{session}");

    let session = create(&fixture, Some("Fix login"), None).expect("created");

    let folder = "/work/app/.claude/worktrees/wt-fix-login";
    assert_eq!(session.cwd, folder);
    assert_eq!(launched_in(&fixture), [folder]);
    assert_eq!(
        fixture.worktrees.created(),
        [(fixture.project, "wt-fix-login".to_owned())]
    );
}

#[test]
fn a_default_session_name_fills_the_template_too() {
    let fixture = fixture();
    fixture.worktrees.set_mode(
        fixture.project,
        WorktreeMode::Create,
        "{provider}-{session}",
    );

    let session = create(&fixture, None, None).expect("created");

    assert_eq!(
        Path::new(&session.cwd)
            .file_name()
            .and_then(|name| name.to_str()),
        Some("claude-claude-1")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_taken_template_name_is_numbered() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Create, "{session}");
    fixture.worktrees.take("fix");
    fixture.worktrees.take("fix-2");

    let session = create(&fixture, Some("Fix"), None).expect("created");

    assert_eq!(session.cwd, "/work/app/.claude/worktrees/fix-3");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn ask_creates_only_when_the_user_says_so_with_the_name_given() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Ask, "{session}");

    let at_root = create(&fixture, Some("One"), Some(ask(false, None))).expect("created");
    let without_answer = create(&fixture, Some("Two"), None).expect("created");
    let in_worktree = create(
        &fixture,
        Some("Three"),
        Some(ask(true, Some(" my-branch "))),
    )
    .expect("created");

    assert_eq!(at_root.cwd, ROOT);
    assert_eq!(without_answer.cwd, ROOT);
    assert_eq!(in_worktree.cwd, "/work/app/.claude/worktrees/my-branch");
    assert_eq!(
        fixture.worktrees.created(),
        [(fixture.project, "my-branch".to_owned())]
    );
}

#[test]
fn a_chosen_name_that_is_taken_or_invalid_creates_no_session() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Ask, "{session}");
    fixture.worktrees.take("taken");

    let taken = create(&fixture, None, Some(ask(true, Some("taken"))));
    let invalid = create(&fixture, None, Some(ask(true, Some("a b"))));

    assert_eq!(
        taken,
        Err(SessionError::WorktreeNameTaken("taken".to_owned()))
    );
    assert_eq!(
        invalid,
        Err(SessionError::InvalidWorktreeName("a b".to_owned()))
    );
    assert!(fixture.open_ids().is_empty());
    assert!(fixture.terminals.started().is_empty());
}

#[test]
fn a_project_no_longer_in_git_launches_at_its_root_instead() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Create, "{session}");
    fixture.worktrees.outside_git(fixture.project);

    let session = create(&fixture, Some("Fix"), None).expect("created");

    assert_eq!(session.cwd, ROOT);
    assert_eq!(launched_in(&fixture), [ROOT]);
    assert!(fixture.worktrees.created().is_empty());
}

#[test]
fn concurrent_creates_never_get_the_same_default_name() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Create, "{session}");
    // Both name their session before either creates its worktree.
    fixture.worktrees.hold_creates_until(2);

    let names: Vec<Option<String>> = std::thread::scope(|scope| {
        #[expect(
            clippy::needless_collect,
            reason = "start both before joining either, so they race"
        )]
        let creating: Vec<_> = (0..2)
            .map(|_| scope.spawn(|| create(&fixture, None, None).expect("created").name))
            .collect();
        creating
            .into_iter()
            .map(|thread| thread.join().expect("created"))
            .collect()
    });

    let mut names: Vec<String> = names.into_iter().flatten().collect();
    names.sort();
    assert_eq!(names, ["Claude 1", "Claude 2"]);
}
