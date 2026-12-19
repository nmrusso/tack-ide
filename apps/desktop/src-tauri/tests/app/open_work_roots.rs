//! The folders the UI may ask the files, changes, language and workflows modules about: the
//! open projects' (with every worktree of their repository) and the open sessions'
//! (`OpenWorkRoots`, the app's `KnownRoots`).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use projects::wiring::ProjectHandlers;
use projects::{CloseProjectCommand, OpenProjectCommand};
use providers::wiring::ProviderHandlers;
use sessions::wiring::SessionHandlers;
use shared::{FixedProcessEnvironment, KnownRoots, SystemClock};
use tack_ide_lib::open_work_roots::OpenWorkRoots;
use terminals::wiring::TerminalHandlers;
use test_support::{ScratchDir, git, open_migrated_database, scratch_dir};

/// A scratch dir holding `project/src` and, next to the project, `secret`.
fn project_scratch() -> ScratchDir {
    let scratch = scratch_dir();
    scratch.folder("project/src");
    scratch.folder("secret");
    scratch
}

fn modules(base: &Path) -> (ProjectHandlers, SessionHandlers) {
    let database = open_migrated_database(base);
    let clock = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            base.display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &settings::wiring::SettingsHandlers::in_memory(),
    );
    let sessions = SessionHandlers::new(
        database.pool().clone(),
        &projects,
        &providers,
        &terminals,
        &settings::wiring::SettingsHandlers::in_memory(),
        clock,
    );
    (projects, sessions)
}

#[test]
fn an_open_projects_folder_and_what_is_inside_it_are_known_nothing_else() {
    let scratch = project_scratch();
    let base = scratch.path().to_path_buf();
    let (projects, sessions) = modules(&base);
    let project = projects
        .open_project
        .handle(OpenProjectCommand {
            path: base.join("project").display().to_string(),
        })
        .expect("project opened");
    let roots = OpenWorkRoots::new(projects.clone(), sessions);

    assert!(roots.contains(&base.join("project")));
    assert!(roots.contains(&base.join("project/src")));
    assert!(!roots.contains(&base.join("secret")));
    assert!(
        !roots.contains(&base.join("project/../secret")),
        "`..` leaves it"
    );
    assert!(!roots.contains(Path::new("/")));

    projects
        .close_project
        .handle(CloseProjectCommand {
            project_id: project.id,
        })
        .expect("closed");
    assert!(
        !roots.contains(&base.join("project")),
        "a closed project is not known"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn every_worktree_of_an_open_projects_repository_is_known_even_one_no_session_runs_in() {
    let scratch = project_scratch();
    let base = scratch.path().to_path_buf();
    let project_dir = base.join("project");
    git(&project_dir, &["init", "--quiet"]);
    git(
        &project_dir,
        &["commit", "--quiet", "--allow-empty", "-m", "start"],
    );
    git(
        &project_dir,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            base.join("sibling").to_str().expect("utf-8"),
        ],
    );
    let (projects, sessions) = modules(&base);
    projects
        .open_project
        .handle(OpenProjectCommand {
            path: project_dir.display().to_string(),
        })
        .expect("project opened");
    let roots = OpenWorkRoots::new(projects, sessions);

    assert!(roots.contains(&base.join("sibling")));
    assert!(!roots.contains(&base.join("secret")));

    git(
        &project_dir,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            base.join("later").to_str().expect("utf-8"),
        ],
    );
    assert!(
        (0..60).any(|_| {
            std::thread::sleep(Duration::from_millis(50));
            roots.contains(&base.join("later"))
        }),
        "a worktree added after the project opened is never known"
    );
}
