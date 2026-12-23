use std::fs::{self, OpenOptions};

use files::{FilesError, ReadFileQuery, WriteFileCommand};
use serde_json::{Value, json};

use crate::support::{Scratch, real};

fn read(scratch: &Scratch, path: &str) -> Value {
    let view = real()
        .handlers
        .read_file
        .handle(ReadFileQuery {
            root: scratch.root_str(),
            path: path.to_owned(),
        })
        .expect("read");
    serde_json::to_value(view).expect("json")
}

fn write(
    scratch: &Scratch,
    path: &str,
    content: &str,
    hash: Option<&Value>,
) -> Result<Value, FilesError> {
    real()
        .handlers
        .write_file
        .handle(WriteFileCommand {
            root: scratch.root_str(),
            path: path.to_owned(),
            content: content.to_owned(),
            expected_hash: hash
                .map(|h| h.as_str().expect("hash").to_owned())
                .unwrap_or_default(),
            overwrite: hash.is_none(),
        })
        .map(|version| serde_json::to_value(version).expect("json"))
}

#[test]
fn reads_text_and_saves_over_the_version_read() {
    let scratch = Scratch::new();
    scratch.write("a.ts", "let a = 1;\n");

    let opened = read(&scratch, "a.ts");
    assert_eq!(opened["kind"], json!("text"));
    assert_eq!(opened["content"], json!("let a = 1;\n"));

    let saved = write(
        &scratch,
        "a.ts",
        "let a = 2;\n",
        Some(&opened["version"]["hash"]),
    )
    .expect("saved");

    assert_eq!(scratch.read("a.ts").as_deref(), Some("let a = 2;\n"));
    assert_eq!(saved["hash"], read(&scratch, "a.ts")["version"]["hash"]);
}

#[test]
fn a_change_on_disk_since_the_read_refuses_the_save() {
    let scratch = Scratch::new();
    scratch.write("a.ts", "let a = 1;\n");
    let opened = read(&scratch, "a.ts");
    // The agent writes the file meanwhile.
    fs::write(scratch.root().join("a.ts"), "let a = 'agent';\n").expect("agent");

    let error = write(
        &scratch,
        "a.ts",
        "let a = 2;\n",
        Some(&opened["version"]["hash"]),
    )
    .expect_err("conflict");

    assert_eq!(error, FilesError::FileChangedSinceRead("a.ts".to_owned()));
    assert_eq!(scratch.read("a.ts").as_deref(), Some("let a = 'agent';\n"));
    // Overwrite is the user's explicit choice.
    write(&scratch, "a.ts", "mine\n", None).expect("overwritten");
    assert_eq!(scratch.read("a.ts").as_deref(), Some("mine\n"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn saving_keeps_the_file_in_place_with_its_permissions() {
    use test_support::unix::PermissionsExt;
    let scratch = Scratch::new();
    scratch.write("run.sh", "echo hi\n");
    let path = scratch.root().join("run.sh");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o750)).expect("chmod");

    write(&scratch, "run.sh", "echo bye\n", None).expect("saved");

    let mode = fs::metadata(&path).expect("meta").permissions().mode() & 0o777;
    assert_eq!(mode, 0o750);
}

#[test]
fn binary_and_too_large_files_are_not_opened_as_text() {
    let scratch = Scratch::new();
    fs::write(
        scratch.root().join("logo.png"),
        [0x89, b'P', b'N', b'G', 0, 1],
    )
    .expect("png");
    let big = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(scratch.root().join("dump.sql"))
        .expect("big");
    big.set_len(5 * 1024 * 1024 + 1).expect("sparse"); // sparse: no disk used

    assert_eq!(
        read(&scratch, "logo.png"),
        json!({ "kind": "binary", "size": 6 })
    );
    assert_eq!(read(&scratch, "dump.sql")["kind"], json!("tooLarge"));
}

#[test]
fn an_image_over_the_limit_of_text_is_shown_up_to_its_own() {
    const MIB: u64 = 1024 * 1024;
    let scratch = Scratch::new();
    let image = |name: &str, size: u64| {
        let path = scratch.root().join(name);
        fs::write(&path, b"\x89PNG\r\n\x1a\n").expect("png");
        let file = OpenOptions::new().write(true).open(path).expect("open");
        file.set_len(size).expect("sparse"); // sparse: no disk used
    };
    image("screen.png", 6 * MIB);
    image("poster.png", 32 * MIB + 1);

    assert_eq!(read(&scratch, "screen.png")["kind"], json!("image"));
    assert_eq!(
        read(&scratch, "poster.png"),
        json!({ "kind": "tooLarge", "size": 32 * MIB + 1, "limit": 32 * MIB })
    );
}

#[test]
fn write_never_creates_a_file() {
    let scratch = Scratch::new();

    assert!(matches!(
        write(&scratch, "new.ts", "x", None),
        Err(FilesError::NotFound(_))
    ));
    assert!(!scratch.exists("new.ts"));
}
