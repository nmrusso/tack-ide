//! What changes in the folder of a Codex session while it works.

use std::path::PathBuf;
use std::time::Duration;

use documents::{FollowCodexFolderCommand, RecordChangedDocumentsCommand};
use test_support::{TIMEOUT, abs, abs_path};

use crate::fakes::{CWD, Fixture, fixture, spelled};

impl Fixture {
    fn session_changed(&self) {
        self.handlers
            .follow_codex_folder
            .handle(FollowCodexFolderCommand {
                session_id: self.session,
            });
    }

    /// The session is a Codex one that runs at `folder`, in a turn when `working`.
    fn codex_at(&self, folder: &str, working: bool) {
        self.sessions.change(self.session, |session| {
            session.followed_folder = Some(abs_path(folder));
            session.working = working;
        });
        self.session_changed();
    }

    fn changed(&self, root: &str, paths: &[&str]) {
        self.handlers
            .record_changed_documents
            .handle(&RecordChangedDocumentsCommand {
                root: abs_path(root),
                paths: paths.iter().map(|path| abs_path(path)).collect(),
            })
            .expect("recorded");
    }

    /// `path` is on the disk, and in its folder's list unless it is ignored.
    fn on_disk(&self, path: &str, ignored: bool) {
        self.files.file(path);
        if !ignored {
            let path = abs_path(path);
            let folder = path.parent().expect("folder").to_path_buf();
            self.watch
                .listed
                .lock()
                .expect("lock")
                .entry(folder)
                .or_default()
                .push(path);
        }
    }

    fn held(&self) -> Vec<PathBuf> {
        self.watch.held.lock().expect("lock").clone()
    }
}

#[test]
fn a_document_that_changes_while_codex_works_is_listed() {
    let mut fixture = fixture();
    fixture.on_disk("/work/app/out/shot.png", false);
    fixture.on_disk("/work/app/main.rs", false);
    fixture.on_disk("/work/app/build/log.txt", true);
    fixture.codex_at(CWD, true);

    fixture.changed(
        CWD,
        &[
            "/work/app/out/shot.png",
            "/work/app/main.rs",
            "/work/app/build/log.txt",
        ],
    );

    assert_eq!(fixture.paths(), spelled(&["/work/app/out/shot.png"]));
    assert_eq!(fixture.added(), [vec![abs_path("/work/app/out/shot.png")]]);
}

#[test]
fn a_change_outside_a_turn_is_not_codexs() {
    let fixture = fixture();
    fixture.on_disk("/work/app/a.png", false);
    fixture.on_disk("/work/app/b.png", false);

    fixture.changed(CWD, &["/work/app/a.png"]);
    fixture.codex_at(CWD, false);
    fixture.changed(CWD, &["/work/app/a.png"]);
    assert!(fixture.paths().is_empty(), "it is not working");

    fixture.codex_at(CWD, true);
    fixture.codex_at(CWD, false);
    fixture.clock.advance(Duration::from_secs(1));
    fixture.changed(CWD, &["/work/app/a.png"]);
    assert_eq!(
        fixture.paths(),
        spelled(&["/work/app/a.png"]),
        "a change is told a moment after it happened"
    );

    fixture.clock.advance(Duration::from_secs(60));
    fixture.changed(CWD, &["/work/app/b.png"]);
    fixture.changed("/work/other", &["/work/app/b.png"]);
    assert_eq!(fixture.paths(), spelled(&["/work/app/a.png"]));
}

#[test]
fn a_checkout_is_not_what_codex_wrote() {
    let fixture = fixture();
    let paths: Vec<String> = (0..200).map(|n| format!("/work/app/{n}.md")).collect();
    for path in &paths {
        fixture.on_disk(path, false);
    }
    fixture.codex_at(CWD, true);
    fixture.changed(CWD, &paths.iter().map(String::as_str).collect::<Vec<_>>());
    fixture.changed(CWD, &[CWD]);
    assert!(fixture.paths().is_empty());
}

#[test]
fn a_document_that_goes_is_told() {
    let mut fixture = fixture();
    fixture.on_disk("/work/app/a.png", false);
    fixture.codex_at(CWD, true);
    fixture.changed(CWD, &["/work/app/a.png"]);
    fixture.added();

    fixture.files.remove("/work/app/a.png");
    fixture.watch.listed.lock().expect("lock").clear();
    fixture.changed(CWD, &["/work/app/a.png", "/work/app/never.png"]);

    assert_eq!(fixture.added(), [Vec::<PathBuf>::new()]);
    assert!(fixture.list()[0].missing);
}

#[test]
fn a_folder_is_followed_while_its_cli_runs_and_let_go_after() {
    let fixture = fixture();
    fixture.session_changed();
    assert!(fixture.held().is_empty(), "Claude says what it writes");

    fixture.codex_at(CWD, false);
    fixture.codex_at(CWD, true);
    assert_eq!(fixture.held(), [abs_path(CWD)], "held once");

    fixture.codex_at("/work/tree", true);
    assert_eq!(fixture.held(), [abs_path("/work/tree")], "it moved");

    fixture.sessions.close(fixture.session);
    fixture.session_changed();
    assert!(fixture.held().is_empty());
    assert_eq!(
        *fixture.watch.calls.lock().expect("lock"),
        [
            format!("hold {}", abs(CWD)),
            format!("hold {}", abs("/work/tree")),
            format!("let go {}", abs(CWD)),
            format!("let go {}", abs("/work/tree")),
        ]
    );
}

#[test]
fn nothing_is_followed_after_the_exit() {
    let fixture = fixture();
    fixture.codex_at(CWD, true);
    fixture.handlers.shutdown();
    assert!(fixture.held().is_empty());
}

/// Runs `meanwhile` while the hold of the session's folder has not ended, then lets it end.
fn while_it_is_being_held(fixture: &Fixture, meanwhile: impl FnOnce()) {
    let (started, go_on) = fixture.watch.next_hold_is_slow();
    let follow = fixture.handlers.follow_codex_folder.clone();
    let session_id = fixture.session;
    std::thread::scope(|scope| {
        scope.spawn(move || follow.handle(FollowCodexFolderCommand { session_id }));
        started.recv_timeout(TIMEOUT).expect("held");
        meanwhile();
        assert!(
            !fixture.held().contains(&abs_path(CWD)),
            "nothing waited for the hold"
        );
        go_on.send(()).expect("it waits");
    });
}

fn codex_is_at(fixture: &Fixture, folder: &str, working: bool) {
    fixture.sessions.change(fixture.session, |session| {
        session.followed_folder = Some(abs_path(folder));
        session.working = working;
    });
}

#[test]
fn a_folder_slow_to_watch_makes_nothing_wait_and_keeps_the_turn_that_began_meanwhile() {
    let fixture = fixture();
    fixture.on_disk("/work/app/a.png", false);
    codex_is_at(&fixture, CWD, false);

    while_it_is_being_held(&fixture, || {
        fixture.codex_at(CWD, true);
        fixture.changed("/work/other", &["/work/other/b.png"]);
    });

    assert_eq!(fixture.held(), [abs_path(CWD)], "held once");
    fixture.changed(CWD, &["/work/app/a.png"]);
    assert_eq!(fixture.paths(), spelled(&["/work/app/a.png"]));
}

#[test]
fn a_folder_the_session_left_while_it_was_being_held_is_let_go() {
    let moved = fixture();
    codex_is_at(&moved, CWD, true);
    while_it_is_being_held(&moved, || moved.codex_at("/work/tree", true));
    assert_eq!(moved.held(), [abs_path("/work/tree")]);

    let closed = fixture();
    codex_is_at(&closed, CWD, true);
    while_it_is_being_held(&closed, || {
        closed.sessions.close(closed.session);
        closed.session_changed();
    });
    assert!(closed.held().is_empty());

    let exiting = fixture();
    codex_is_at(&exiting, CWD, true);
    while_it_is_being_held(&exiting, || exiting.handlers.shutdown());
    assert!(exiting.held().is_empty());
}
