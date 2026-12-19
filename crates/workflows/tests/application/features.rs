//! `{feature}` (Spec Kit, Kiro): the folder named like the branch, else the most recently
//! changed one, else the one picked; and the picker's list.

use workflows::{
    ListArtifactsQuery, ListWorkflowFeaturesQuery, ReadTaskListsQuery, ResolveSessionWorkflowQuery,
    TaskListFile,
};

use crate::fakes::{Fixture, PROFILE, ROOT, fixture};

/// A Spec Kit repository with three features; `003-search` changed last.
fn spec_kit() -> Fixture {
    let fixture = fixture();
    for (feature, modified) in [("001-photos", 100), ("002-chat", 200), ("003-search", 300)] {
        fixture
            .files
            .write(ROOT, &format!("specs/{feature}/spec.md"), "# Spec");
        fixture.files.write(
            ROOT,
            &format!("specs/{feature}/tasks.md"),
            &format!("- [X] T001 {feature}\n- [ ] T002\n"),
        );
        fixture
            .files
            .touch(ROOT, &format!("specs/{feature}"), modified);
    }
    fixture
}

fn feature_of(fixture: &Fixture, branch: &str, picked: Option<&str>) -> Option<String> {
    fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
            feature: picked.map(str::to_owned),
            ticket: None,
        })
        .expect("resolved")
        .feature
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_feature_is_the_branch_folder_else_the_most_recent() {
    let fixture = spec_kit();
    assert_eq!(
        feature_of(&fixture, "002-chat", None).as_deref(),
        Some("002-chat")
    );
    assert_eq!(
        feature_of(&fixture, "main", None).as_deref(),
        Some("003-search")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_picked_feature_wins() {
    let fixture = spec_kit();
    assert_eq!(
        feature_of(&fixture, "002-chat", Some("001-photos")).as_deref(),
        Some("001-photos")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_artifacts_and_tasks_follow_the_feature() {
    let fixture = spec_kit();
    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: ROOT.to_owned(),
            branch: Some("001-photos".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let tasks = artifacts.iter().find(|a| a.id == "tasks").expect("tasks");
    assert_eq!(tasks.files[0].path, "specs/001-photos/tasks.md");
    let progress = tasks.files[0].progress.as_ref().expect("progress");
    assert_eq!((progress.done, progress.total), (1, 2), "`[X]` is done");

    let lists = fixture
        .handlers
        .read_task_lists
        .handle(ReadTaskListsQuery {
            root: ROOT.to_owned(),
            branch: Some("main".to_owned()),
            session_name: None,
            files: vec![TaskListFile {
                artifact_id: "tasks".to_owned(),
                path: "specs/002-chat/tasks.md".to_owned(),
            }],
            feature: Some("002-chat".to_owned()),
            ticket: None,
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
fn the_picker_lists_the_features_most_recent_first() {
    let fixture = spec_kit();
    let features = fixture
        .handlers
        .list_workflow_features
        .handle(ListWorkflowFeaturesQuery {
            root: ROOT.to_owned(),
            branch: Some("001-photos".to_owned()),
            feature: None,
        })
        .expect("features");
    assert_eq!(features.dir.as_deref(), Some("specs"));
    let names: Vec<_> = features
        .features
        .iter()
        .map(|feature| (feature.name.as_str(), feature.modified_ms))
        .collect();
    assert_eq!(
        names,
        vec![("003-search", 300), ("002-chat", 200), ("001-photos", 100)]
    );
    assert_eq!(features.current.as_deref(), Some("001-photos"));
    assert_eq!(features.branch_feature.as_deref(), Some("001-photos"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_profile_without_features_has_no_picker() {
    let fixture = fixture();
    fixture.source.set(ROOT, PROFILE);
    let features = fixture
        .handlers
        .list_workflow_features
        .handle(ListWorkflowFeaturesQuery {
            root: ROOT.to_owned(),
            branch: None,
            feature: None,
        })
        .expect("features");
    assert_eq!(features.dir, None);
    assert!(features.features.is_empty());
    assert_eq!(features.current, None);
}
