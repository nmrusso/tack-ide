use files::{FilesError, ReadFileQuery};
use serde_json::json;

use crate::fakes::{at, fixture, root};

fn read(path: &str) -> ReadFileQuery {
    ReadFileQuery {
        root: root(),
        path: path.to_owned(),
    }
}

#[test]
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
    assert!(fixture.fs.read_whole.lock().expect("lock").is_empty());
}

/// `size` bytes that start as a PNG.
fn png(size: usize) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.resize(size, 0);
    bytes
}

#[test]
fn an_image_has_a_limit_of_its_own_whatever_its_name() {
    const MIB: usize = 1024 * 1024;
    let fixture = fixture();
    fixture.fs.bytes(&at("screen"), png(32 * MIB));
    fixture.fs.bytes(&at("poster.png"), png(32 * MIB + 1));
    fixture.fs.bytes(&at("fake.png"), vec![b'a'; 5 * MIB + 1]);
    let json = |path: &str| {
        let view = fixture.handlers.read_file.handle(read(path));
        serde_json::to_value(view.expect("read")).expect("json")
    };

    let screen = json("screen");
    assert_eq!(screen["kind"], json!("image"));
    assert!(
        screen["data"]
            .as_str()
            .expect("data")
            .starts_with("data:image/png;base64,")
    );
    fixture.fs.read_whole.lock().expect("lock").clear();

    assert_eq!(
        json("poster.png"),
        json!({ "kind": "tooLarge", "size": 32 * MIB + 1, "limit": 32 * MIB })
    );
    assert_eq!(
        json("fake.png"),
        json!({ "kind": "tooLarge", "size": 5 * MIB + 1, "limit": 5 * MIB }),
        "told by its first bytes"
    );
    assert!(
        fixture.fs.read_whole.lock().expect("lock").is_empty(),
        "neither was read whole to find out"
    );
}

#[test]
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

#[test]
fn raster_previews_use_the_file_signature() {
    for (bytes, mime) in [
        (&b"\x89PNG\r\n\x1a\n"[..], "png"),
        (b"\xff\xd8\xff", "jpeg"),
        (b"GIF89a", "gif"),
        (b"RIFF0000WEBP", "webp"),
    ] {
        let fixture = fixture();
        fixture.fs.bytes(&at("preview"), bytes.to_vec());
        let view = fixture
            .handlers
            .read_file
            .handle(read("preview"))
            .expect("read");
        let result = serde_json::to_value(view).expect("json");
        assert_eq!(result["kind"], "image");
        assert!(
            result["data"]
                .as_str()
                .expect("data")
                .starts_with(&format!("data:image/{mime};base64,"))
        );
    }
}
