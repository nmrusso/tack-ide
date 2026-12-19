use workflows::{ListArtifactsQuery, WorkflowError};

use crate::fakes::{ROOT, fixture, with_profile};

fn query(branch: &str) -> ListArtifactsQuery {
    ListArtifactsQuery {
        root: ROOT.to_owned(),
        branch: Some(branch.to_owned()),
        session_name: None,
        feature: None,
        ticket: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_every_artifact_with_its_files() {
    let fixture = with_profile();
    fixture.files.write(
        ROOT,
        ".CHANGELOG/ABC-1/PLAN.md",
        "- [x] T1\n- [>] T2\n- [!] T3\n- [ ] T4\n",
    );
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/notes.md", "# Notes");
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/sub/deep.md", "too deep for *.md");
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-2/PLAN.md", "- [ ] other ticket");

    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(query("ABC-1"))
        .expect("listed")
        .artifacts;

    let ids: Vec<_> = artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    assert_eq!(ids, vec!["plan", "feature", "other"]);

    let plan = &artifacts[0];
    assert_eq!(plan.label, "Plan");
    assert_eq!(plan.files.len(), 1);
    assert_eq!(plan.files[0].path, ".CHANGELOG/ABC-1/PLAN.md");
    assert!(plan.files[0].exists);
    let progress = plan.files[0].progress.clone().expect("progress");
    assert_eq!((progress.done, progress.total, progress.blocked), (1, 4, 1));
    assert_eq!(progress.current.as_deref(), Some("T2"));

    let feature = &artifacts[1];
    assert_eq!(feature.files[0].path, ".CHANGELOG/ABC-1/feature.md");
    assert!(!feature.files[0].exists);
    assert_eq!(feature.files[0].progress, None);

    // The glob leaves out what `path` artifacts claim (PLAN.md).
    let other: Vec<_> = artifacts[2]
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(other, vec![".CHANGELOG/ABC-1/notes.md"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_ticket_artifacts_name_the_missing_variable() {
    let fixture = with_profile();
    let artifacts = fixture
        .handlers
        .list_artifacts
        .handle(query("main"))
        .expect("listed")
        .artifacts;
    assert!(artifacts.iter().all(|artifact| artifact.files.is_empty()));
    assert!(
        artifacts
            .iter()
            .all(|artifact| artifact.missing_variable.as_deref() == Some("ticket"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_profile_it_says_so() {
    let fixture = fixture();
    let error = fixture
        .handlers
        .list_artifacts
        .handle(query("ABC-1"))
        .expect_err("no profile");
    assert!(matches!(error, WorkflowError::NoProfile), "{error:?}");
}
