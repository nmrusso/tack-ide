use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use test_support::unix::symlink;

use workflows::{
    CreateWorkflowProfileCommand, ListArtifactsQuery, ReadArtifactDocumentQuery,
    ResolveSessionWorkflowQuery, WorkflowError,
};

use files::FilesError;
use shared::FailureCause;
use test_support::{ScratchDir, eventually, scratch_dir};

use crate::support::{SDD_PROFILE, module, root_of};

fn resolve(scratch: &ScratchDir) -> Result<Option<String>, WorkflowError> {
    module()
        .handlers
        .resolve_session_workflow
        .handle(ResolveSessionWorkflowQuery {
            root: root_of(scratch),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .map(|view| view.profile.map(|profile| profile.name))
}

#[test]
fn creates_the_sdd_profile_and_never_overwrites_it() {
    let scratch = scratch_dir();
    let module = module();
    let create = || {
        module
            .handlers
            .create_workflow_profile
            .handle(CreateWorkflowProfileCommand {
                root: root_of(&scratch),
            })
    };

    let created = create().expect("created");
    assert_eq!(created.name, "SDD");
    let path = scratch.path().join(".tack/workflow.toml");
    let text = fs::read_to_string(&path).expect("profile on disk");
    assert!(text.starts_with("# Workflow profile"), "{text}");
    assert!(
        !scratch.path().join(".aiside").exists(),
        "nothing legacy written"
    );
    assert_eq!(resolve(&scratch).ok(), Some(Some("SDD".to_owned())));

    fs::write(&path, "my own edits").expect("user edit");
    assert!(matches!(
        create(),
        Err(WorkflowError::ProfileAlreadyExists(_))
    ));
    assert_eq!(fs::read_to_string(&path).expect("kept"), "my own edits");
}

#[test]
fn creating_in_a_missing_folder_fails() {
    let scratch = scratch_dir();
    let missing = scratch.path().join("nope");
    let error = module()
        .handlers
        .create_workflow_profile
        .handle(CreateWorkflowProfileCommand {
            root: missing.display().to_string(),
        })
        .expect_err("missing root");
    assert!(matches!(error, WorkflowError::NotFound(_)), "{error:?}");
    assert!(!missing.exists());
}

#[test]
fn without_a_profile_file_there_is_no_profile() {
    let scratch = scratch_dir();
    assert_eq!(resolve(&scratch).ok(), Some(None));
}

#[test]
fn a_legacy_profile_file_alone_is_used() {
    let scratch = scratch_dir();
    scratch.write(".aiside/workflow.toml", named("Legacy"));
    assert_eq!(resolve(&scratch).ok(), Some(Some("Legacy".to_owned())));
}

#[test]
fn the_new_profile_file_wins_over_the_legacy_one() {
    let scratch = scratch_dir();
    scratch.write(".aiside/workflow.toml", named("Legacy"));
    scratch.write(".tack/workflow.toml", named("New"));
    assert_eq!(resolve(&scratch).ok(), Some(Some("New".to_owned())));
}

#[test]
fn a_legacy_profile_file_is_never_written_next_to() {
    let scratch = scratch_dir();
    scratch.write(".aiside/workflow.toml", named("Legacy"));
    let error = module()
        .handlers
        .create_workflow_profile
        .handle(CreateWorkflowProfileCommand {
            root: root_of(&scratch),
        })
        .expect_err("the legacy file is the repository's profile");
    assert!(
        matches!(error, WorkflowError::ProfileAlreadyExists(_)),
        "{error:?}"
    );
    assert!(!scratch.path().join(".tack").exists());
}

/// The SDD profile under another `name`.
fn named(name: &str) -> String {
    SDD_PROFILE.replace("name = \"SDD\"", &format!("name = \"{name}\""))
}

#[test]
fn an_invalid_or_newer_profile_file_is_reported() {
    let scratch = scratch_dir();
    scratch.write(".tack/workflow.toml", "version = 1\n[workflow\n");
    assert!(matches!(
        resolve(&scratch),
        Err(WorkflowError::InvalidProfile(_))
    ));
    scratch.write(".tack/workflow.toml", "version = 3\n");
    assert!(matches!(
        resolve(&scratch),
        Err(WorkflowError::UnsupportedVersion { found: 3, .. })
    ));
}

#[test]
fn lists_and_reads_the_artifacts_on_disk() {
    let scratch = scratch_dir();
    scratch.write(".tack/workflow.toml", SDD_PROFILE);
    scratch.write(".CHANGELOG/ABC-1/PLAN.md", "- [x] one\n- [ ] two\n");
    scratch.write(".CHANGELOG/ABC-1/feature.md", "# Feature\n");
    scratch.write(".CHANGELOG/ABC-1/notes.md", "notes\n");
    scratch.write(".CHANGELOG/ABC-1/deeper/skip.md", "too deep\n");
    let module = module();

    let artifacts = module
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root_of(&scratch),
            branch: Some("ABC-1".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts;
    let progress = artifacts[0].files[0]
        .progress
        .clone()
        .expect("plan progress");
    assert_eq!((progress.done, progress.total), (1, 2));
    assert!(artifacts[1].files[0].exists);
    let other: Vec<_> = artifacts[2]
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(other, vec![".CHANGELOG/ABC-1/notes.md"]);

    let document = module
        .handlers
        .read_artifact_document
        .handle(ReadArtifactDocumentQuery {
            root: root_of(&scratch),
            path: ".CHANGELOG/ABC-1/feature.md".to_owned(),
        })
        .expect("read");
    assert_eq!(document.content, "# Feature\n");
}

#[test]
fn a_symlink_out_of_the_root_is_refused() {
    let outside = scratch_dir();
    outside.write("secret.md", "secret\n");
    let scratch = scratch_dir();
    fs::create_dir_all(scratch.path().join("docs")).expect("docs");
    symlink(
        outside.path().join("secret.md"),
        scratch.path().join("docs/link.md"),
    )
    .expect("symlink");

    let error = module()
        .handlers
        .read_artifact_document
        .handle(ReadArtifactDocumentQuery {
            root: root_of(&scratch),
            path: "docs/link.md".to_owned(),
        })
        .expect_err("outside");
    assert!(
        matches!(error, WorkflowError::PathOutsideRoot(_)),
        "{error:?}"
    );
}

#[test]
fn a_document_too_large_is_not_read() {
    let scratch = scratch_dir();
    scratch.write("big.md", "x".repeat(5 * 1024 * 1024));
    let error = module()
        .handlers
        .read_artifact_document
        .handle(ReadArtifactDocumentQuery {
            root: root_of(&scratch),
            path: "big.md".to_owned(),
        })
        .expect_err("too large");
    assert!(matches!(error, WorkflowError::TooLarge { .. }), "{error:?}");
}

#[test]
fn a_profile_that_cannot_be_read_keeps_its_cause() {
    let scratch = scratch_dir();
    // A folder where the profile file goes: reading it fails.
    fs::create_dir_all(scratch.path().join(".tack/workflow.toml")).expect("blocking folder");

    let error = resolve(&scratch).expect_err("the profile cannot be read");

    assert!(matches!(error, WorkflowError::Io { .. }), "{error:?}");
    let cause = error.source().expect("a cause");
    let held = cause
        .downcast_ref::<FailureCause>()
        .expect("a failure cause");
    assert!(
        matches!(
            held.downcast_ref::<FilesError>(),
            Some(FilesError::NotAFile(_))
        ),
        "{cause:?}"
    );
}

/// Where a repository's own profile is read from.
const PROFILES: [&str; 2] = [".tack/workflow.toml", ".aiside/workflow.toml"];
/// The largest profile read, in bytes.
const LARGEST: usize = 256 * 1024;

/// A root whose profile file `file` is a link to `target`.
fn linked_profile(file: &str, target: &Path) -> ScratchDir {
    let scratch = scratch_dir();
    let link = scratch.path().join(file);
    fs::create_dir_all(link.parent().expect("folder")).expect("profile folder");
    symlink(target, link).expect("link");
    scratch
}

#[test]
fn a_profile_that_links_out_of_the_root_is_refused() {
    let outside = scratch_dir();
    let target = outside.write("profile.toml", SDD_PROFILE);
    for file in PROFILES {
        let error = resolve(&linked_profile(file, &target)).expect_err("outside");
        assert!(
            matches!(&error, WorkflowError::PathOutsideRoot(path) if path == file),
            "{error:?}"
        );
    }

    let scratch = scratch_dir();
    outside.write("workflow.toml", SDD_PROFILE);
    symlink(outside.path(), scratch.path().join(".tack")).expect("link");
    let error = resolve(&scratch).expect_err("outside");
    assert!(
        matches!(error, WorkflowError::PathOutsideRoot(_)),
        "{error:?}"
    );
}

#[test]
fn a_profile_that_links_to_a_file_of_the_root_is_read() {
    let scratch = scratch_dir();
    scratch.write("docs/profile.toml", SDD_PROFILE);
    scratch.folder(".tack");
    // The target with the system's separators: Windows does not follow a link whose relative
    // target is `/`-separated.
    let target: PathBuf = ["..", "docs", "profile.toml"].iter().collect();
    symlink(target, scratch.path().join(".tack/workflow.toml")).expect("link");
    assert_eq!(resolve(&scratch).ok(), Some(Some("SDD".to_owned())));
}

#[test]
fn a_profile_is_read_up_to_its_largest_size_only() {
    let padded =
        |size: usize| format!("{SDD_PROFILE}#{}", "x".repeat(size - SDD_PROFILE.len() - 1));
    for file in PROFILES {
        let scratch = scratch_dir();
        scratch.write(file, padded(LARGEST));
        assert_eq!(resolve(&scratch).ok(), Some(Some("SDD".to_owned())));

        scratch.write(file, padded(LARGEST + 1));
        let error = resolve(&scratch).expect_err("too large");
        assert!(
            matches!(&error, WorkflowError::TooLarge { path, bytes }
                if path == file && *bytes == LARGEST as u64 + 1),
            "{error:?}"
        );
    }
}

#[test]
fn a_profile_that_is_not_text_is_invalid() {
    let scratch = scratch_dir();
    scratch.write(".tack/workflow.toml", [0xff, 0xfe]);
    assert!(matches!(
        resolve(&scratch),
        Err(WorkflowError::InvalidProfile(_))
    ));
}

/// Set only for the child of the test below.
const ENDLESS_CHILD: &str = "TACK_WORKFLOWS_ENDLESS_PROFILE_TEST";
/// The child's address space, in KiB: reading without an end fails instead of taking the
/// machine's memory.
const CHILD_MEMORY_KIB: u32 = 1024 * 1024;

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: Windows has no endless device (`/dev/zero`) a file can link to, nor `/bin/sh`"
)]
fn a_profile_that_links_to_an_endless_device_is_refused() {
    // The memory is bounded on Linux only: macOS has no `ulimit -v`. Elsewhere the child still
    // has to end in time.
    let bounded = if cfg!(target_os = "linux") {
        "ulimit -v \"$1\" && shift && exec \"$@\""
    } else {
        "shift && exec \"$@\""
    };
    let mut child = Command::new("/bin/sh")
        .args(["-c", bounded, "sh"])
        .arg(CHILD_MEMORY_KIB.to_string())
        .arg(std::env::current_exe().expect("test binary"))
        .args([
            "profile_files::endless_profile_child",
            "--exact",
            "--ignored",
            "--test-threads=1",
        ])
        .env(ENDLESS_CHILD, "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("child test");
    let ended = eventually(Duration::from_secs(60), || {
        child.try_wait().expect("child state").is_some()
    });
    if !ended {
        child.kill().expect("killed");
    }
    let output = child.wait_with_output().expect("child output");
    let ran = String::from_utf8_lossy(&output.stdout);
    assert!(
        ended && output.status.success() && ran.contains("1 passed"),
        "the child test failed:\n{ran}{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "run by `a_profile_that_links_to_an_endless_device_is_refused` in a child process with little memory"]
fn endless_profile_child() {
    if std::env::var_os(ENDLESS_CHILD).is_none() {
        return;
    }
    for file in PROFILES {
        let error = resolve(&linked_profile(file, Path::new("/dev/zero"))).expect_err("endless");
        assert!(
            matches!(error, WorkflowError::PathOutsideRoot(_)),
            "{error:?}"
        );
    }
}

fn create(scratch: &ScratchDir) -> Result<(), WorkflowError> {
    module()
        .handlers
        .create_workflow_profile
        .handle(CreateWorkflowProfileCommand {
            root: root_of(scratch),
        })
        .map(|_| ())
}

#[test]
fn a_profile_is_not_created_through_a_folder_that_links_out_of_the_root() {
    let outside = scratch_dir();
    for target in [outside.path().to_path_buf(), outside.path().join("missing")] {
        let scratch = scratch_dir();
        symlink(&target, scratch.path().join(".tack")).expect("link");
        let error = create(&scratch).expect_err("outside");
        assert!(
            matches!(error, WorkflowError::PathOutsideRoot(_)),
            "{error:?}"
        );
    }
    assert_eq!(
        fs::read_dir(outside.path()).expect("outside").count(),
        0,
        "nothing written outside"
    );

    // A link that stays in the root is the project's own choice.
    let scratch = scratch_dir();
    scratch.folder("config");
    symlink("config", scratch.path().join(".tack")).expect("link");
    create(&scratch).expect("created");
    assert!(scratch.path().join("config/workflow.toml").is_file());
}
