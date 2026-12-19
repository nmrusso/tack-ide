use changes::{ChangesError, FileContent, ReadFileAtRevisionQuery};

use crate::fakes::{FEATURE, fixture};

fn read(path: &str, revision: Option<&str>) -> ReadFileAtRevisionQuery {
    ReadFileAtRevisionQuery {
        directory: FEATURE.to_owned(),
        path: path.to_owned(),
        revision: revision.map(str::to_owned),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_a_file_at_a_revision() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.blob(
        "h1",
        "src/lib.rs",
        FileContent::Text("fn a() {}\n".to_owned()),
    );

    let view = fixture
        .handlers
        .read_file_at_revision
        .handle(read("src/lib.rs", Some("HEAD")))
        .expect("read");

    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(
        json,
        serde_json::json!({ "kind": "text", "text": "fn a() {}\n" })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_revision_reads_the_working_tree() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture.git.on_disk(FEATURE, "notes.txt", "draft\n");

    let view = fixture
        .handlers
        .read_file_at_revision
        .handle(read("notes.txt", None))
        .expect("read");

    let json = serde_json::to_value(&view).expect("serializable");
    assert_eq!(
        json,
        serde_json::json!({ "kind": "text", "text": "draft\n" })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn missing_and_binary_files_come_back_without_content() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    fixture
        .git
        .blob("h1", "logo.png", FileContent::Binary { size: 2048 });

    let binary = fixture
        .handlers
        .read_file_at_revision
        .handle(read("logo.png", Some("HEAD")))
        .expect("read");
    let missing = fixture
        .handlers
        .read_file_at_revision
        .handle(read("new.rs", Some("HEAD")))
        .expect("read");

    assert_eq!(
        serde_json::to_value(&binary).expect("json"),
        serde_json::json!({ "kind": "binary", "size": 2048 })
    );
    assert_eq!(
        serde_json::to_value(&missing).expect("json"),
        serde_json::json!({ "kind": "missing" })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_unknown_revision_is_not_found() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));

    let error = fixture
        .handlers
        .read_file_at_revision
        .handle(read("a.rs", Some("nope")))
        .expect_err("unknown");

    assert_eq!(error, ChangesError::RevisionNotFound("nope".to_owned()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn paths_that_leave_the_worktree_and_option_like_revisions_are_rejected() {
    let fixture = fixture();
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));

    let escaping = fixture
        .handlers
        .read_file_at_revision
        .handle(read("../secret", None))
        .expect_err("escaping");
    let option = fixture
        .handlers
        .read_file_at_revision
        .handle(read("a.rs", Some("--output=/tmp/x")))
        .expect_err("option");
    let path_in_revision = fixture
        .handlers
        .read_file_at_revision
        .handle(read("a.rs", Some("HEAD:other.rs")))
        .expect_err("rev:path");

    assert!(matches!(escaping, ChangesError::InvalidPath { .. }));
    assert_eq!(
        option,
        ChangesError::InvalidRevision("--output=/tmp/x".to_owned())
    );
    assert_eq!(
        path_in_revision,
        ChangesError::InvalidRevision("HEAD:other.rs".to_owned())
    );
}
