use std::path::PathBuf;

use files::{FilesError, RevealInSystemCommand};

use crate::fakes::{ROOT, at, fixture};

fn reveal(path: &str) -> RevealInSystemCommand {
    RevealInSystemCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
fn shows_an_entry_or_the_root_in_the_file_manager() {
    let fixture = fixture();
    fixture.fs.file(&at("a.txt"), "");

    fixture
        .handlers
        .reveal_in_system
        .handle(reveal("a.txt"))
        .expect("shown");
    fixture
        .handlers
        .reveal_in_system
        .handle(reveal(""))
        .expect("shown");

    assert_eq!(
        *fixture.revealer.revealed.lock().expect("lock"),
        [PathBuf::from(at("a.txt")), PathBuf::from(ROOT)]
    );
}

#[test]
fn nothing_outside_the_root_is_shown() {
    let fixture = fixture();

    assert!(matches!(
        fixture
            .handlers
            .reveal_in_system
            .handle(reveal("../../outside")),
        Err(FilesError::OutsideRoot(_))
    ));
    assert!(fixture.revealer.revealed.lock().expect("lock").is_empty());
}
