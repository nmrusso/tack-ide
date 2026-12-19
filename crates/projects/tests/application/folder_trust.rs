//! Trusting projects: who decides about a folder (`trusted_roots`, what other modules ask, and
//! `GetFolderTrust`), and what a change of mind publishes.

use std::path::Path;
use std::time::Duration;

use projects::{
    CloseProjectCommand, FolderTrustView, GetFolderTrustQuery, ProjectError, ProjectId,
    ProjectTrustChanged, SetProjectTrustCommand,
};
use test_support::drain;

use crate::fakes::{Fixture, fixture, open};

const APP: &str = "/work/app";

impl Fixture {
    fn set_trust(&self, id: &str, trusted: bool) {
        let view = self
            .handlers
            .set_project_trust
            .handle(SetProjectTrustCommand {
                project_id: id.to_owned(),
                trusted,
            })
            .expect("saved");
        assert_eq!(view.trusted, trusted);
    }

    /// Whether the existing folder `path` is trusted.
    fn trusts(&self, path: &str) -> bool {
        self.inspector.directory(path, path);
        self.handlers.trusted_roots().trusts(Path::new(path))
    }

    fn decision(&self, path: &str) -> FolderTrustView {
        self.handlers
            .get_folder_trust
            .handle(GetFolderTrustQuery {
                path: path.to_owned(),
            })
            .expect("absolute")
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_new_project_is_untrusted_until_trusted_and_the_trust_can_be_taken_back() {
    let mut fixture = fixture();
    let id = fixture.open_project(APP);
    let project_id = ProjectId::parse(&id).expect("uuid");
    assert!(!fixture.trusts(APP));

    fixture.set_trust(&id, true);
    assert!(fixture.trusts(APP));
    assert!(fixture.trusts("/work/app/src"), "what is inside it");

    fixture.set_trust(&id, true);
    fixture.set_trust(&id, false);
    assert!(!fixture.trusts(APP));
    assert_eq!(
        drain(&mut fixture.trust_changed),
        [true, false].map(|trusted| ProjectTrustChanged {
            project_id,
            trusted
        }),
        "published once per change"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_in_no_project_is_untrusted() {
    let fixture = fixture();
    let id = fixture.open_project(APP);
    fixture.set_trust(&id, true);

    assert!(!fixture.trusts("/work/elsewhere"));
    assert!(!fixture.trusts("/work/app-other"), "a shared name prefix");
    assert!(!fixture.trusts("/work"), "trust never reaches up");
    assert_eq!(
        fixture.decision("/work/elsewhere"),
        FolderTrustView {
            trusted: false,
            project_id: None,
        }
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_that_is_missing_relative_or_leads_out_of_the_project_is_untrusted() {
    let fixture = fixture();
    let id = fixture.open_project(APP);
    fixture.set_trust(&id, true);
    fixture
        .inspector
        .directory("/work/app/link", "/work/elsewhere");
    let trusted = fixture.handlers.trusted_roots();

    assert!(!trusted.trusts(Path::new("/work/app/link")));
    assert!(!trusted.trusts(Path::new("/work/app/gone")));
    assert!(!trusted.trusts(Path::new("app")));
    assert_eq!(
        fixture
            .handlers
            .get_folder_trust
            .handle(GetFolderTrustQuery {
                path: "app".to_owned()
            }),
        Err(ProjectError::RelativePath("app".to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn worktrees_follow_their_project_even_one_created_after_the_last_listing() {
    let fixture = fixture();
    fixture.git.repository(APP);
    fixture.git.add_outside(APP, "/work/app-fix", "fix");
    fixture
        .inspector
        .directory("/work/app-fix", "/work/app-fix");
    let id = fixture.open_project(APP);
    assert!(!fixture.trusts("/work/app-fix"));
    assert_eq!(
        fixture.decision("/work/app-fix").project_id,
        Some(id.clone())
    );

    fixture.set_trust(&id, true);
    assert!(fixture.trusts("/work/app-fix"));
    assert!(
        fixture.trusts("/work/app-fix/src"),
        "a session's folder in it"
    );

    fixture.clock.advance(Duration::from_secs(5));
    fixture.git.add_outside(APP, "/work/app-later", "later");
    assert!(fixture.trusts("/work/app-later"));

    fixture.set_trust(&id, false);
    assert!(!fixture.trusts("/work/app-fix"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_untrusted_project_inside_a_trusted_one_stays_untrusted_even_closed() {
    let fixture = fixture();
    let outer = fixture.open_project("/work");
    let cloned = fixture.open_project("/work/cloned");
    fixture.set_trust(&outer, true);

    assert!(!fixture.trusts("/work/cloned"));
    assert_eq!(
        fixture.decision("/work/cloned"),
        FolderTrustView {
            trusted: false,
            project_id: Some(cloned.clone()),
        }
    );
    fixture
        .handlers
        .close_project
        .handle(CloseProjectCommand { project_id: cloned })
        .expect("closed");
    assert!(!fixture.trusts("/work/cloned/src"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_and_opening_again_keeps_the_decision() {
    let fixture = fixture();
    let id = fixture.open_project(APP);
    fixture.set_trust(&id, true);
    fixture
        .handlers
        .close_project
        .handle(CloseProjectCommand { project_id: id })
        .expect("closed");

    let reopened = fixture.handlers.open_project.handle(open(APP));

    assert!(reopened.expect("reopened").trusted);
}

#[test]
fn an_unknown_project_cannot_be_trusted() {
    let fixture = fixture();
    let unknown = ProjectId::new().to_string();
    let trust = |project_id: &str| {
        fixture
            .handlers
            .set_project_trust
            .handle(SetProjectTrustCommand {
                project_id: project_id.to_owned(),
                trusted: true,
            })
    };

    assert_eq!(
        trust(&unknown),
        Err(ProjectError::ProjectNotFound(unknown.clone()))
    );
    assert_eq!(
        trust("nope"),
        Err(ProjectError::InvalidId("nope".to_owned()))
    );
}
