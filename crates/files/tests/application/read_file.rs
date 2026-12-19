use files::{FilesError, ReadFileQuery};
use serde_json::json;

use crate::fakes::{ROOT, at, fixture};

fn read(path: &str) -> ReadFileQuery {
    ReadFileQuery {
        root: ROOT.to_owned(),
        path: path.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_text_file_opens_with_its_content_and_version() {
    let fixture = fixture();
    fixture.fs.file(&at("notes.md"), "# Notes\n");

    let view = fixture
        .handlers
        .read_file
        .handle(read("notes.md"))
        .expect("read");

    let json = serde_json::to_value(&view).expect("json");
    assert_eq!(json["kind"], json!("text"));
    assert_eq!(json["content"], json!("# Notes\n"));
    assert_eq!(json["version"]["hash"].as_str().expect("hash").len(), 16);
    assert!(json["version"]["modifiedMs"].as_u64().expect("mtime") > 0);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_binary_file_is_not_opened_as_text() {
    let fixture = fixture();
    fixture
        .fs
        .bytes(&at("logo.png"), vec![0x89, b'P', b'N', b'G', 0, 0, 1]);

    let view = fixture
        .handlers
        .read_file
        .handle(read("logo.png"))
        .expect("read");

    assert_eq!(
        serde_json::to_value(&view).expect("json"),
        json!({ "kind": "binary", "size": 7 })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_over_the_limit_is_not_read() {
    let fixture = fixture();
    fixture
        .fs
        .bytes(&at("dump.sql"), vec![b'a'; 5 * 1024 * 1024 + 1]);

    let view = fixture
        .handlers
        .read_file
        .handle(read("dump.sql"))
        .expect("read");

    let json = serde_json::to_value(&view).expect("json");
    assert_eq!(json["kind"], json!("tooLarge"));
    assert_eq!(json["limit"], json!(5 * 1024 * 1024));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_or_a_missing_file_cannot_be_read() {
    let fixture = fixture();
    fixture.fs.dir(&at("src"));

    assert_eq!(
        fixture.handlers.read_file.handle(read("src")),
        Err(FilesError::NotAFile("src".to_owned()))
    );
    assert!(matches!(
        fixture.handlers.read_file.handle(read("missing.txt")),
        Err(FilesError::NotFound(_))
    ));
}
