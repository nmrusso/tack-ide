use projects::{
    ListOpenProjectsQuery, ProjectError, ProjectId, UpdateProjectSettingsCommand, WorktreeModeView,
};

use crate::fakes::fixture;

fn update(mode: WorktreeModeView, template: &str, id: &str) -> UpdateProjectSettingsCommand {
    UpdateProjectSettingsCommand {
        project_id: id.to_owned(),
        worktree_mode: mode,
        worktree_name_template: template.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_new_project_creates_no_worktrees_and_names_them_after_the_session() {
    let fixture = fixture();
    fixture.open_project("/work/app");

    let project = &fixture
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {})[0];

    assert_eq!(project.worktree_mode, WorktreeModeView::Off);
    assert_eq!(project.worktree_name_template, "{session}");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn changes_the_worktree_mode_and_template() {
    let fixture = fixture();
    fixture.git.repository("/work/app");
    let id = fixture.open_project("/work/app");

    let view = fixture
        .handlers
        .update_project_settings
        .handle(update(
            WorktreeModeView::Ask,
            " wt-{provider}-{session} ",
            &id,
        ))
        .expect("updated");

    assert_eq!(view.worktree_mode, WorktreeModeView::Ask);
    assert_eq!(view.worktree_name_template, "wt-{provider}-{session}");
    let listed = &fixture
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {})[0];
    assert_eq!(listed, &view);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_template_it_cannot_fill_in_changes_nothing() {
    let fixture = fixture();
    let id = fixture.open_project("/work/app");

    let result = fixture.handlers.update_project_settings.handle(update(
        WorktreeModeView::Create,
        "{ticket}",
        &id,
    ));

    assert_eq!(
        result,
        Err(ProjectError::InvalidNameTemplate("{ticket}".to_owned()))
    );
    let listed = &fixture
        .handlers
        .list_open_projects
        .handle(ListOpenProjectsQuery {})[0];
    assert_eq!(listed.worktree_mode, WorktreeModeView::Off);
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = fixture();
    let unknown = ProjectId::new().to_string();

    let result = fixture.handlers.update_project_settings.handle(update(
        WorktreeModeView::Create,
        "{session}",
        &unknown,
    ));

    assert_eq!(result, Err(ProjectError::ProjectNotFound(unknown)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_outside_git_cannot_create_or_ask_for_worktrees_but_can_turn_them_off() {
    let fixture = fixture();
    let id = fixture.open_project("/work/plain");

    for mode in [WorktreeModeView::Create, WorktreeModeView::Ask] {
        let result =
            fixture
                .handlers
                .update_project_settings
                .handle(update(mode, "{session}", &id));
        assert_eq!(
            result,
            Err(ProjectError::NotAGitRepository("/work/plain".to_owned())),
            "{mode:?}"
        );
    }
    let off = fixture
        .handlers
        .update_project_settings
        .handle(update(WorktreeModeView::Off, "wt-{session}", &id))
        .expect("off is always fine");
    assert_eq!(off.worktree_mode, WorktreeModeView::Off);
    assert_eq!(off.worktree_name_template, "wt-{session}");
}
