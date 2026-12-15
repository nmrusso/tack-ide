//! The SDD profile this repository uses for itself (`PLAN.md`, `feature.md` and `tests.md` in
//! `.CHANGELOG/<branch>/`), on a fixture copy of it with one plan (`tests/fixtures/sdd-repo`):
//! the repository's own planning files are never read. The fixture is copied to a scratch dir
//! and the branch is passed explicitly, so git never runs inside this repository.

use std::fs;
use std::path::{Path, PathBuf};

use test_support::{ScratchDir, scratch_dir};
use workflows::{
    ListArtifactsQuery, ReadTaskListsQuery, ResolveSessionWorkflowQuery, TaskListFile,
};

use crate::support::{module, root_of};

const BRANCH: &str = "sample-feature";

/// Copies the folder `from` (files and folders, recursively) into `to`.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("folder");
    for entry in fs::read_dir(from).expect("fixture listed") {
        let entry = entry.expect("fixture entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("fixture copied");
        }
    }
}

/// A scratch repository root holding the fixture's profile and plan.
fn sdd_repo() -> ScratchDir {
    let root = scratch_dir();
    copy_tree(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdd-repo"),
        root.path(),
    );
    root
}

#[test]
fn the_repository_profile_loads_and_finds_its_own_plan() {
    let module = module();
    let repo = sdd_repo();
    let root = root_of(&repo);

    let workflow = module
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root.clone(),
            branch: Some(BRANCH.to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("the repository profile is valid");
    let profile = workflow.profile.expect("the repository has a profile");
    assert_eq!(profile.version, 1);
    assert_eq!(
        workflow.ticket.map(|ticket| ticket.id).as_deref(),
        Some(BRANCH)
    );

    let artifacts = module
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root.clone(),
            branch: Some(BRANCH.to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let files: Vec<_> = artifacts
        .iter()
        .filter(|artifact| ["plan", "feature", "tests"].contains(&artifact.id.as_str()))
        .map(|artifact| (artifact.files[0].path.clone(), artifact.files[0].exists))
        .collect();
    assert_eq!(
        files,
        vec![
            (format!(".CHANGELOG/{BRANCH}/PLAN.md"), true),
            (format!(".CHANGELOG/{BRANCH}/feature.md"), true),
            (format!(".CHANGELOG/{BRANCH}/tests.md"), true),
        ]
    );

    // Only the `## Tasks` list counts, not the acceptance checkboxes.
    let plans = module
        .handlers
        .read_task_lists
        .handle(ReadTaskListsQuery {
            root,
            branch: Some(BRANCH.to_owned()),
            session_name: None,
            feature: None,
            files: vec![TaskListFile {
                artifact_id: "plan".to_owned(),
                path: format!(".CHANGELOG/{BRANCH}/PLAN.md"),
            }],
            ticket: None,
        })
        .expect("plan read")
        .lists;
    let plan = &plans[0];
    let tasks: Vec<_> = plan
        .tasks
        .iter()
        .filter(|task| task.depth == 0)
        .map(|task| task.text.split_whitespace().next().unwrap_or_default())
        .collect();
    assert_eq!(tasks, ["T1", "T2", "T3"], "{plan:?}");
}
