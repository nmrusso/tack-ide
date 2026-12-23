use documents::ForgetGoneSessionsCommand;

use crate::fakes::{Fixture, fixture};

fn forget(fixture: &Fixture) {
    fixture
        .handlers
        .forget_gone_sessions
        .handle(ForgetGoneSessionsCommand)
        .expect("forgotten");
}

#[test]
fn the_documents_of_a_session_go_when_nothing_can_bring_it_back() {
    let mut fixture = fixture();
    fixture.files.file("/tmp/a.md");
    fixture.tool("Write", "/tmp/a.md", None);
    fixture.added();

    forget(&fixture);
    assert_eq!(fixture.paths().len(), 1, "it is open");

    let kept = &fixture.sessions.in_a_set;
    kept.lock().expect("lock").insert(fixture.session);
    fixture.sessions.close(fixture.session);
    forget(&fixture);
    assert_eq!(fixture.paths().len(), 1, "a saved set can bring it back");
    assert!(fixture.added().is_empty());

    fixture.sessions.in_a_set.lock().expect("lock").clear();
    forget(&fixture);
    assert!(fixture.paths().is_empty());
    assert_eq!(fixture.added().len(), 1);
}
