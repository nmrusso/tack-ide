//! The Changes module's git on the real trust rules, which list worktrees with git themselves: a
//! repository's filter drivers run where its project is trusted, worktrees included.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use changes::ReadWorktreeFileStatusQuery;
use changes::wiring::ChangesHandlers;
use projects::wiring::ProjectHandlers;
use projects::{OpenProjectCommand, SetProjectTrustCommand};
use shared::SystemClock;
use test_support::{close_database, git, open_migrated_database, scratch_dir};

use crate::support::data_dir;

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_repositorys_filter_runs_only_while_its_project_is_trusted() {
    let scratch = scratch_dir();
    let marker = scratch.path().join("marker");
    let folder = scratch.folder("app");
    git(&folder, &["init", "-q", "-b", "main"]);
    fs::write(folder.join(".gitattributes"), "*.txt filter=marking\n").expect("attributes");
    fs::write(folder.join("notes.txt"), "one\n").expect("notes");
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "notes"]);
    let linked = scratch.path().join("linked");
    let path = linked.to_str().expect("utf-8");
    git(&folder, &["worktree", "add", "-q", "-b", "linked", path]);
    let clean = format!("echo ran >> '{}'; cat", marker.display());
    git(&folder, &["config", "filter.marking.clean", &clean]);
    for root in [&folder, &linked] {
        fs::write(root.join("notes.txt"), "two\n").expect("changed");
    }
    let database = open_migrated_database(&data_dir(&scratch));
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let changes = ChangesHandlers::new(projects.trusted_roots());
    let runs = |root: &Path| {
        let status = changes
            .read_worktree_file_status
            .handle(ReadWorktreeFileStatusQuery {
                root: root.display().to_string(),
            })
            .expect("status");
        assert_eq!(status.entries.len(), 1, "{status:?}");
        fs::remove_file(&marker).is_ok()
    };
    assert!(!runs(&folder), "in no project");
    let project = projects
        .open_project
        .handle(OpenProjectCommand {
            path: folder.display().to_string(),
        })
        .expect("opened");
    assert!(!runs(&folder) && !runs(&linked), "a new project");

    for trusted in [true, false] {
        projects
            .set_project_trust
            .handle(SetProjectTrustCommand {
                project_id: project.id.clone(),
                trusted,
            })
            .expect("saved");
        assert_eq!(runs(&folder), trusted, "the project, trusted: {trusted}");
        assert_eq!(runs(&linked), trusted, "its worktree, trusted: {trusted}");
    }
    close_database(database);
}
