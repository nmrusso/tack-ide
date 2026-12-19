//! Conventions detected on real fixture trees (Spec Kit, Kiro, SDD) and their feature folders,
//! through the production module (real filesystem and `git`).

use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use workflows::{
    ListArtifactsQuery, ListWorkflowFeaturesQuery, ResolveSessionWorkflowQuery, WorkflowPresetView,
    WorkflowSourceView,
};

use test_support::{git, scratch_dir};

use crate::support::{SDD_PROFILE, module, repo, root_of};

#[test]
fn a_spec_kit_repository_is_detected_and_its_branch_feature_used() {
    let repo = repo(&[
        ("specs/001-photos/spec.md", "# Photos\n"),
        (
            "specs/001-photos/tasks.md",
            "- [X] T001 Setup\n- [ ] T002 Models\n",
        ),
        ("specs/002-chat/spec.md", "# Chat\n"),
        ("specs/002-chat/plan.md", "# Plan\n"),
        (
            "specs/002-chat/tasks.md",
            "## Phase 3.1\n- [X] T001\n- [X] T002 [P]\n- [ ] T003\n",
        ),
        ("specs/002-chat/contracts/api.md", "# API\n"),
    ]);
    git(repo.path(), &["checkout", "--quiet", "-b", "002-chat"]);
    let handlers = module().handlers;

    let workflow = handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root_of(&repo),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(workflow.source, Some(WorkflowSourceView::Detected));
    assert_eq!(workflow.preset, Some(WorkflowPresetView::SpecKit));
    assert_eq!(workflow.feature.as_deref(), Some("002-chat"));

    let artifacts = handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root_of(&repo),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let files: Vec<(&str, &str, bool)> = artifacts
        .iter()
        .flat_map(|artifact| {
            artifact
                .files
                .iter()
                .map(move |file| (artifact.id.as_str(), file.path.as_str(), file.exists))
        })
        .collect();
    assert_eq!(
        files,
        vec![
            ("spec", "specs/002-chat/spec.md", true),
            ("plan", "specs/002-chat/plan.md", true),
            ("tasks", "specs/002-chat/tasks.md", true),
            ("other", "specs/002-chat/contracts/api.md", true),
        ]
    );
    let tasks = artifacts.iter().find(|a| a.id == "tasks").expect("tasks");
    let progress = tasks.files[0].progress.as_ref().expect("progress");
    assert_eq!((progress.done, progress.total), (2, 3));
}

/// Sets the modification time of `folder` and of everything directly in it to `at`.
fn changed_at(folder: &Path, at: SystemTime) {
    for entry in std::fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        File::options()
            .append(true)
            .open(&path)
            .and_then(|file| file.set_modified(at))
            .expect("modified");
    }
    let mut options = File::options();
    options.read(true);
    // Windows opens a folder only with `FILE_FLAG_BACKUP_SEMANTICS`, and changes its times only
    // with `FILE_WRITE_ATTRIBUTES` (read access is refused that).
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.access_mode(0x0100).custom_flags(0x0200_0000);
    }
    options
        .open(folder)
        .and_then(|file| file.set_modified(at))
        .expect("modified");
}

#[test]
fn a_kiro_tree_without_git_uses_the_most_recently_changed_feature() {
    let scratch = scratch_dir();
    scratch.write(".kiro/specs/login/requirements.md", "# Requirements\n");
    scratch.write(".kiro/specs/login/tasks.md", "- [x] 1. Old\n");
    scratch.write(".kiro/specs/search/design.md", "# Design\n");
    scratch.write(
        ".kiro/specs/search/tasks.md",
        "# Implementation Plan\n\n- [x] 1. Set up\n- [-] 2. Index\n  - [ ]* 2.1 Tests\n",
    );
    let an_hour_ago = SystemTime::now() - Duration::from_secs(3600);
    changed_at(&scratch.path().join(".kiro/specs/login"), an_hour_ago);
    changed_at(
        &scratch.path().join(".kiro/specs/search"),
        an_hour_ago + Duration::from_secs(60),
    );
    let handlers = module().handlers;

    let features = handlers
        .list_workflow_features
        .handle(ListWorkflowFeaturesQuery {
            root: root_of(&scratch),
            branch: None,
            feature: None,
        })
        .expect("features");
    assert_eq!(features.dir.as_deref(), Some(".kiro/specs"));
    let names: Vec<_> = features.features.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["search", "login"]);
    assert!(features.features[0].modified_ms > features.features[1].modified_ms);
    assert_eq!(features.current.as_deref(), Some("search"));
    assert_eq!(features.branch_feature, None);

    let artifacts = handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root_of(&scratch),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let tasks = artifacts.iter().find(|a| a.id == "tasks").expect("tasks");
    let progress = tasks.files[0].progress.as_ref().expect("progress");
    assert_eq!((progress.done, progress.total), (1, 3));
    assert_eq!(progress.current.as_deref(), Some("2. Index"));

    let picked = handlers
        .list_workflow_features
        .handle(ListWorkflowFeaturesQuery {
            root: root_of(&scratch),
            branch: None,
            feature: Some("login".to_owned()),
        })
        .expect("features");
    assert_eq!(picked.current.as_deref(), Some("login"));
}

#[test]
fn an_sdd_repository_is_detected_with_the_ticket_from_the_branch() {
    let repo = repo(&[(".CHANGELOG/ABC-12/PLAN.md", "- [x] T1\n- [>] T2\n")]);
    git(repo.path(), &["checkout", "--quiet", "-b", "ABC-12"]);
    let workflow = module()
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root_of(&repo),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(workflow.preset, Some(WorkflowPresetView::Sdd));
    assert_eq!(
        workflow.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-12")
    );
}

#[test]
fn the_repository_file_wins_over_a_detected_convention() {
    let scratch = scratch_dir();
    scratch.write("specs/001-photos/spec.md", "# Photos\n");
    scratch.write(".tack/workflow.toml", SDD_PROFILE);
    let workflow = module()
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root_of(&scratch),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(workflow.source, Some(WorkflowSourceView::Repo));
    assert_eq!(workflow.preset, None);
}

#[test]
fn a_plain_folder_has_no_workflow() {
    let scratch = scratch_dir();
    scratch.write("specs/readme.md", "not spec kit\n");
    let workflow = module()
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root_of(&scratch),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(workflow.source, Some(WorkflowSourceView::None));
    assert_eq!(workflow.profile, None);
}
