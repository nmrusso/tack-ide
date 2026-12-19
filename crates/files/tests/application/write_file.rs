use files::{FilesError, ReadFileQuery, WriteFileCommand};

use crate::fakes::{ROOT, at, fixture};

fn hash_of(fixture: &crate::fakes::Fixture, path: &str) -> String {
    let view = fixture
        .handlers
        .read_file
        .handle(ReadFileQuery {
            root: ROOT.to_owned(),
            path: path.to_owned(),
        })
        .expect("read");
    serde_json::to_value(&view).expect("json")["version"]["hash"]
        .as_str()
        .expect("text")
        .to_owned()
}

/// `None`: the user chose "Overwrite".
fn write(path: &str, content: &str, expected_hash: Option<String>) -> WriteFileCommand {
    WriteFileCommand {
        root: ROOT.to_owned(),
        path: path.to_owned(),
        content: content.to_owned(),
        overwrite: expected_hash.is_none(),
        expected_hash: expected_hash.unwrap_or_default(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn saves_when_the_file_is_still_the_version_read() {
    let fixture = fixture();
    fixture.fs.file(&at("a.ts"), "let a = 1;");
    let hash = hash_of(&fixture, "a.ts");

    let version = fixture
        .handlers
        .write_file
        .handle(write("a.ts", "let a = 2;", Some(hash.clone())))
        .expect("saved");

    assert_eq!(
        fixture.fs.content(&at("a.ts")).as_deref(),
        Some("let a = 2;")
    );
    assert_ne!(version.hash, hash);
    assert_eq!(version.hash, hash_of(&fixture, "a.ts"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn refuses_to_save_over_a_change_made_on_disk_since_it_was_read() {
    let fixture = fixture();
    fixture.fs.file(&at("a.ts"), "let a = 1;");
    let hash = hash_of(&fixture, "a.ts");
    // The agent rewrites the file while the editor holds it.
    fixture.fs.file(&at("a.ts"), "let a = 'agent';");

    let error = fixture
        .handlers
        .write_file
        .handle(write("a.ts", "let a = 2;", Some(hash)))
        .expect_err("conflict");

    assert_eq!(error, FilesError::FileChangedSinceRead("a.ts".to_owned()));
    assert_eq!(
        fixture.fs.content(&at("a.ts")).as_deref(),
        Some("let a = 'agent';")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_touch_without_content_change_is_not_a_conflict() {
    let fixture = fixture();
    fixture.fs.file(&at("a.ts"), "same");
    let hash = hash_of(&fixture, "a.ts");
    fixture.fs.file(&at("a.ts"), "same"); // new mtime, same bytes

    fixture
        .handlers
        .write_file
        .handle(write("a.ts", "new", Some(hash)))
        .expect("saved");

    assert_eq!(fixture.fs.content(&at("a.ts")).as_deref(), Some("new"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn overwrite_saves_over_a_change_on_disk() {
    let fixture = fixture();
    fixture.fs.file(&at("a.ts"), "read");
    let hash = hash_of(&fixture, "a.ts");
    fixture.fs.file(&at("a.ts"), "agent");

    fixture
        .handlers
        .write_file
        .handle(WriteFileCommand {
            overwrite: true,
            ..write("a.ts", "mine", Some(hash))
        })
        .expect("saved");

    assert_eq!(fixture.fs.content(&at("a.ts")).as_deref(), Some("mine"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_wrong_or_empty_expected_hash_is_a_conflict() {
    let fixture = fixture();
    fixture.fs.file(&at("a.ts"), "x");

    for hash in ["", "0000000000000000"] {
        assert_eq!(
            fixture
                .handlers
                .write_file
                .handle(write("a.ts", "y", Some(hash.to_owned()))),
            Err(FilesError::FileChangedSinceRead("a.ts".to_owned()))
        );
    }
    assert_eq!(fixture.fs.content(&at("a.ts")).as_deref(), Some("x"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn never_creates_a_file_nor_writes_a_folder() {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));

    assert!(matches!(
        fixture
            .handlers
            .write_file
            .handle(write("new.ts", "x", None)),
        Err(FilesError::NotFound(_))
    ));
    assert_eq!(
        fixture.handlers.write_file.handle(write("src", "x", None)),
        Err(FilesError::NotAFile("src".to_owned()))
    );
    assert!(fixture.fs.writes.lock().expect("lock").is_empty());
}
