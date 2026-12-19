use test_support::unix::symlink;

use assist::AssistError;
use assist::wiring::project_files;
use test_support::scratch_dir;

#[test]
fn the_root_is_an_existing_folder_made_canonical() {
    let project = scratch_dir();
    project.write("src/lib.rs", "fn main() {}\n");
    let files = project_files();

    assert_eq!(
        files.canonical_root(&project.path().join("src/..")).ok(),
        Some(project.path().to_path_buf())
    );
    assert!(matches!(
        files.canonical_root(&project.path().join("src/lib.rs")),
        Err(AssistError::NotFound(_))
    ));
    assert!(matches!(
        files.canonical_root(&project.path().join("missing")),
        Err(AssistError::NotFound(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_is_given_relative_to_the_root_and_must_stay_inside_it() {
    let project = scratch_dir();
    let outside = scratch_dir();
    project.write("src/lib.rs", "fn main() {}\n");
    outside.write("secret.txt", "s3cr3t");
    symlink(
        outside.path().join("secret.txt"),
        project.path().join("link.txt"),
    )
    .expect("symlink");
    let files = project_files();
    let root = project.path();

    assert_eq!(
        files.file_in_root(root, "src/lib.rs").ok(),
        Some("src/lib.rs".to_owned())
    );
    assert_eq!(
        files
            .file_in_root(
                root,
                &project.path().join("src/lib.rs").display().to_string()
            )
            .ok(),
        Some("src/lib.rs".to_owned())
    );
    assert!(matches!(
        files.file_in_root(root, "../x"),
        Err(AssistError::NotFound(_) | AssistError::OutsideRoot(_))
    ));
    assert!(matches!(
        files.file_in_root(root, "link.txt"),
        Err(AssistError::OutsideRoot(_))
    ));
    assert!(matches!(
        files.file_in_root(
            root,
            &outside.path().join("secret.txt").display().to_string()
        ),
        Err(AssistError::OutsideRoot(_))
    ));
    assert!(matches!(
        files.file_in_root(root, "src"),
        Err(AssistError::NotFound(_))
    ));
}

#[test]
fn a_mention_is_read_as_text_unless_binary_or_too_large() {
    let project = scratch_dir();
    project.write("notes.md", "# Notes\n");
    project.write("logo.png", [0x89_u8, b'P', b'N', b'G', 0, 1, 2]);
    project.write("latin1.txt", [b'c', b'a', b'f', 0xE9]);
    project.write("big.txt", "a".repeat(2048));
    let files = project_files();
    let root = project.path();

    assert_eq!(
        files.read_text(root, "notes.md", 1024).ok(),
        Some("# Notes\n".to_owned())
    );
    for unusable in ["logo.png", "latin1.txt", "big.txt"] {
        assert!(
            matches!(
                files.read_text(root, unusable, 1024),
                Err(AssistError::UnusableMention { .. })
            ),
            "{unusable}"
        );
    }
    assert!(matches!(
        files.read_text(root, "missing.md", 1024),
        Err(AssistError::NotFound(_))
    ));
}
