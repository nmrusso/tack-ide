use workflows::{ResolveSessionWorkflowQuery, WorkflowError};

use crate::fakes::{PROFILE, ROOT, fixture, with_profile};

fn query(branch: Option<&str>) -> ResolveSessionWorkflowQuery {
    ResolveSessionWorkflowQuery {
        root: ROOT.to_owned(),
        branch: branch.map(str::to_owned),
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
fn without_a_profile_there_is_no_profile_and_no_ticket() {
    let fixture = fixture();
    fixture.git.branch(ROOT, "ABC-1");
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(None))
        .expect("resolved");
    assert_eq!(view.profile, None);
    assert_eq!(view.ticket, None);
    assert_eq!(view.branch.as_deref(), Some("ABC-1"));
    assert_eq!(view.root, ROOT);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn derives_the_ticket_and_its_link_from_the_given_branch() {
    let fixture = with_profile();
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(Some("ABC-12")))
        .expect("resolved");
    let profile = view.profile.expect("profile");
    assert_eq!((profile.name.as_str(), profile.version), ("SDD", 1));
    let ticket = view.ticket.expect("ticket");
    assert_eq!(ticket.id, "ABC-12");
    assert_eq!(
        ticket.url.as_deref(),
        Some("https://tracker.example.com/issue/ABC-12")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_branch_it_asks_git() {
    let fixture = with_profile();
    fixture.git.branch(ROOT, "XY-3");
    for blank in [None, Some("  ")] {
        let view = fixture
            .handlers
            .resolve_session_workflow
            .handle(query(blank))
            .expect("resolved");
        assert_eq!(view.branch.as_deref(), Some("XY-3"));
        assert_eq!(view.ticket.map(|ticket| ticket.id).as_deref(), Some("XY-3"));
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_branch_that_does_not_match_has_no_ticket() {
    let fixture = with_profile();
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(Some("main")))
        .expect("resolved");
    assert!(view.profile.is_some());
    assert_eq!(view.ticket, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn when_git_fails_the_branch_is_unknown() {
    let fixture = with_profile();
    fixture.git.fail();
    let view = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(None))
        .expect("resolved anyway");
    assert_eq!(view.branch, None);
    assert_eq!(view.ticket, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_invalid_profile_is_a_clear_error() {
    let fixture = fixture();
    fixture
        .source
        .set(ROOT, "version = 1\n[workflow]\nname = \"x\"\nbogus = 1\n");
    let error = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(Some("ABC-1")))
        .expect_err("invalid");
    assert!(
        matches!(&error, WorkflowError::InvalidProfile(message) if message.contains("bogus")),
        "{error:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_newer_profile_version_is_unsupported() {
    let fixture = fixture();
    fixture
        .source
        .set(ROOT, &PROFILE.replace("version = 1", "version = 3"));
    let error = fixture
        .handlers
        .resolve_session_workflow
        .handle(query(Some("ABC-1")))
        .expect_err("newer");
    assert!(matches!(
        error,
        WorkflowError::UnsupportedVersion {
            found: 3,
            supported: 2
        }
    ));
}

#[test]
fn the_root_must_be_absolute() {
    let fixture = with_profile();
    let error = fixture
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: "repo".to_owned(),
            branch: None,
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect_err("relative");
    assert!(matches!(error, WorkflowError::InvalidInput(_)), "{error:?}");
}
