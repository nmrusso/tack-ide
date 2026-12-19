//! A session that gets its own worktree, in a project whose `.claude` or `.claude/worktrees` is
//! a link: no session and no worktree, with the real Project module and the real `git`.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use test_support::unix::symlink;

use projects::{UpdateProjectSettingsCommand, WorktreeModeView};
use providers::ProviderKindView;
use sessions::{
    CreateSessionCommand, ListOpenSessionsQuery, SessionError, SessionView, WorktreeChoiceView,
};
use test_support::{git, scratch_dir};

use crate::support::{App, CollectedOutput};

/// The app with a project in git whose sessions get a worktree in `mode`.
fn app(mode: WorktreeModeView) -> App {
    let app = App::start();
    let root = app.root.path();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "initial"]);
    app.projects
        .update_project_settings
        .handle(UpdateProjectSettingsCommand {
            project_id: app.project_id.clone(),
            worktree_mode: mode,
            worktree_name_template: "{session}".to_owned(),
        })
        .expect("updated");
    app
}

fn create(app: &App, worktree: Option<WorktreeChoiceView>) -> Result<SessionView, SessionError> {
    app.sessions.create_session.handle(
        CreateSessionCommand {
            project_id: app.project_id.clone(),
            provider: ProviderKindView::Claude,
            name: None,
            worktree,
            cols: 80,
            rows: 24,
            launch_options: None,
        },
        Arc::new(CollectedOutput::default()),
    )
}

fn entries(folder: &Path) -> usize {
    fs::read_dir(folder).expect("listed").count()
}

#[test]
fn a_session_gets_no_worktree_through_a_link() {
    let chosen = || {
        Some(WorktreeChoiceView {
            create: true,
            name: Some("mine".to_owned()),
        })
    };
    for (mode, choice) in [
        (WorktreeModeView::Create, None),
        (WorktreeModeView::Ask, chosen()),
    ] {
        for link in [&[".claude"][..], &[".claude", "worktrees"]] {
            let skills = scratch_dir();
            let app = app(mode);
            // Component by component: the app names it with the system's separators.
            let link = link
                .iter()
                .fold(app.root.path().to_path_buf(), |folder, name| {
                    folder.join(name)
                });
            fs::create_dir_all(link.parent().expect("parent")).expect("folders");
            symlink(skills.path(), &link).expect("link");

            let refused = create(&app, choice.clone());

            assert_eq!(
                refused,
                Err(SessionError::WorktreesFolderLinked(
                    link.display().to_string()
                ))
            );
            assert_eq!(entries(skills.path()), 0, "nothing is written there");
            assert!(
                app.sessions
                    .list_open_sessions
                    .handle(ListOpenSessionsQuery {})
                    .is_empty()
            );
        }
    }
}

#[test]
fn a_session_gets_its_worktree_in_real_folders() {
    let app = app(WorktreeModeView::Create);

    let session = create(&app, None).expect("created");

    let worktrees = app.root.path().join(".claude").join("worktrees");
    assert!(
        Path::new(&session.cwd).starts_with(&worktrees),
        "{}",
        session.cwd
    );
}
