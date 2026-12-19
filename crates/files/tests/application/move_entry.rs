use files::{FilesError, MoveEntryCommand};

use crate::fakes::{ROOT, at, fixture};

fn move_to(path: &str, target_dir: &str) -> MoveEntryCommand {
    MoveEntryCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
        target_dir: target_dir.to_owned(),
    }
}

fn tree() -> crate::fakes::Fixture {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));
    fixture.fs.dir(&at("src/ui"));
    fixture.fs.file(&at("src/ui/view.tsx"), "v");
    fixture.fs.dir(&at("lib"));
    fixture.fs.file(&at("a.txt"), "a");
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn moves_a_file_into_a_folder() {
    let fixture = tree();

    let view = fixture
        .handlers
        .move_entry
        .handle(move_to("a.txt", "lib"))
        .expect("moved");

    assert_eq!(view.path, at("lib/a.txt"));
    assert!(!fixture.fs.exists(&at("a.txt")));
    assert_eq!(fixture.fs.content(&at("lib/a.txt")).as_deref(), Some("a"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn moves_a_folder_with_its_content_up_to_the_root() {
    let fixture = tree();

    fixture
        .handlers
        .move_entry
        .handle(move_to("src/ui", ""))
        .expect("moved");

    assert_eq!(fixture.fs.content(&at("ui/view.tsx")).as_deref(), Some("v"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_cannot_move_into_itself_or_below_it() {
    let fixture = tree();

    for target in ["src", "src/ui"] {
        let error = fixture
            .handlers
            .move_entry
            .handle(move_to("src", target))
            .expect_err("refused");
        assert!(
            matches!(error, FilesError::MoveIntoItself { .. }),
            "{error:?}"
        );
    }
    assert!(fixture.fs.exists(&at("src/ui/view.tsx")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn moving_into_its_own_folder_is_a_no_op() {
    let fixture = tree();

    let view = fixture
        .handlers
        .move_entry
        .handle(move_to("src/ui/view.tsx", "src/ui"))
        .expect("unchanged");

    assert_eq!(view.path, at("src/ui/view.tsx"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_replaces_an_entry_in_the_target() {
    let fixture = tree();
    fixture.fs.file(&at("lib/a.txt"), "other");

    assert!(matches!(
        fixture.handlers.move_entry.handle(move_to("a.txt", "lib")),
        Err(FilesError::AlreadyExists(_))
    ));
    assert_eq!(
        fixture.fs.content(&at("lib/a.txt")).as_deref(),
        Some("other")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_target_must_be_a_folder() {
    let fixture = tree();

    assert!(matches!(
        fixture.handlers.move_entry.handle(move_to("lib", "a.txt")),
        Err(FilesError::NotADirectory(_))
    ));
}
