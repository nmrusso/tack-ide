use workflows::{CreateWorkflowProfileCommand, ResolveSessionWorkflowQuery, WorkflowError};

use crate::fakes::{ROOT, fixture, with_profile};

fn create() -> CreateWorkflowProfileCommand {
    CreateWorkflowProfileCommand {
        root: ROOT.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creates_the_bundled_sdd_profile() {
    let fixture = fixture();
    let profile = fixture
        .handlers
        .create_workflow_profile
        .handle(create())
        .expect("created");
    assert_eq!((profile.name.as_str(), profile.version), ("SDD", 1));
    let text = fixture.source.text(ROOT).expect("stored");
    assert!(text.contains("version = 1"), "{text}");

    let resolved = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: ROOT.to_owned(),
            branch: Some("ABC-5".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("resolved");
    assert_eq!(
        resolved.ticket.map(|ticket| ticket.id).as_deref(),
        Some("ABC-5")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_replaces_an_existing_profile() {
    let fixture = with_profile();
    let before = fixture.source.text(ROOT);
    let error = fixture
        .handlers
        .create_workflow_profile
        .handle(create())
        .expect_err("exists");
    assert!(
        matches!(error, WorkflowError::ProfileAlreadyExists(_)),
        "{error:?}"
    );
    assert_eq!(fixture.source.text(ROOT), before);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_invalid_existing_profile_is_not_replaced_either() {
    let fixture = fixture();
    fixture.source.set(ROOT, "this is not toml");
    assert!(matches!(
        fixture.handlers.create_workflow_profile.handle(create()),
        Err(WorkflowError::ProfileAlreadyExists(_))
    ));
    assert_eq!(
        fixture.source.text(ROOT).as_deref(),
        Some("this is not toml")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_legacy_profile_counts_as_existing() {
    let fixture = fixture();
    fixture.source.set_legacy(ROOT, "version = 1\n");
    let error = fixture
        .handlers
        .create_workflow_profile
        .handle(create())
        .expect_err("exists");
    assert!(
        matches!(&error, WorkflowError::ProfileAlreadyExists(path) if path.ends_with(".aiside/workflow.toml")),
        "{error:?}"
    );
    assert_eq!(fixture.source.text(ROOT), None);
    assert_eq!(
        fixture.source.legacy_text(ROOT).as_deref(),
        Some("version = 1\n")
    );
}
