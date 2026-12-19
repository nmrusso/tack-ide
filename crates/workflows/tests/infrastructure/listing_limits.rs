//! The same limits on the real filesystem: links to one large file, files too large to read,
//! folders with too many files, and what counts as a file.

use std::fs;
use std::path::Path;
use std::process::Command;
use test_support::unix::symlink;

use test_support::{ScratchDir, logged, scratch_dir};
use workflows::{
    ListArtifactsQuery, MAX_CURRENT_TASK_CHARS, MAX_FILE_BYTES, MAX_READ_BYTES, MAX_WALK_FILES,
};

use crate::support::{module, root_of};

fn with_profile(artifacts: &str) -> ScratchDir {
    let scratch = scratch_dir();
    scratch.write(
        ".tack/workflow.toml",
        format!("version = 1\n[workflow]\nname = \"P\"\n{artifacts}"),
    );
    scratch
}

fn artifact(id: &str, glob: &str, kind: &str) -> String {
    format!("[[artifacts]]\nid = \"{id}\"\nglob = \"{glob}\"\nkind = \"{kind}\"\n")
}

/// What the listing of a repository has.
struct Listed {
    /// Per artifact, each file's path, whether it is there and its current task.
    files: Vec<Vec<(String, bool, Option<String>)>>,
    is_cut: bool,
}

fn list(repo: &ScratchDir) -> Listed {
    let listing = module()
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: root_of(repo),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed");
    Listed {
        files: listing
            .artifacts
            .into_iter()
            .map(|artifact| {
                artifact
                    .files
                    .into_iter()
                    .map(|file| {
                        let current = file.progress.and_then(|progress| progress.current);
                        (file.path, file.exists, current)
                    })
                    .collect()
            })
            .collect(),
        is_cut: listing.is_cut,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn links_to_one_huge_task_keep_a_short_text_each() {
    let repo = with_profile(&artifact("t", "p/*", "tasks"));
    repo.write("big.md", format!("- [>] {}", "A".repeat(1024 * 1024)));
    fs::create_dir(repo.path().join("p")).expect("folder");
    for n in 0..50 {
        symlink("../big.md", repo.path().join(format!("p/{n}.md"))).expect("link");
    }

    let listed = list(&repo);

    assert_eq!(listed.files[0].len(), 50);
    for (_, _, current) in &listed.files[0] {
        let current = current.as_deref().expect("current");
        assert_eq!(current.chars().count(), MAX_CURRENT_TASK_CHARS);
    }
    assert!(!listed.is_cut);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn files_too_large_to_read_spend_the_budget_and_are_logged_once() {
    let repo = with_profile(&format!(
        "{}{}",
        artifact("t", "p/*", "tasks"),
        artifact("d", "p/*", "doc")
    ));
    fs::create_dir(repo.path().join("p")).expect("folder");
    let big = fs::File::create(repo.path().join("big.md")).expect("created");
    big.set_len(MAX_FILE_BYTES + 1).expect("sparse");
    for n in 0..40 {
        symlink("../big.md", repo.path().join(format!("p/{n:02}.md"))).expect("link");
    }

    let (listed, log) = logged(|| list(&repo));

    assert!(listed.files.iter().all(|files| files.len() == 40));
    assert!(listed.files.iter().flatten().all(|(_, exists, _)| *exists));
    assert!(listed.is_cut);
    assert_eq!(log.matches("could not be read").count(), 1, "{log}");
    let tried = MAX_READ_BYTES / MAX_FILE_BYTES;
    assert!(log.contains(&format!("count={tried}")), "{log}");
}

#[test]
fn a_folder_with_too_many_files_is_cut_and_says_so() {
    // None matches: they are looked at, not kept.
    let repo = with_profile(&artifact("d", "d/**/*.md", "doc"));
    let folders = 4;
    for folder in 0..folders {
        let dir = repo.path().join(format!("d/{folder}"));
        fs::create_dir_all(&dir).expect("folder");
        for n in 0..=MAX_WALK_FILES / folders {
            fs::File::create(dir.join(n.to_string())).expect("created");
        }
    }

    let listed = list(&repo);

    assert!(listed.files[0].is_empty());
    assert!(listed.is_cut);
}

#[test]
fn walks_every_folder_of_a_nested_tree() {
    let repo = with_profile(&artifact("d", "d/**/*.md", "doc"));
    let files = [
        "d/a.md",
        "d/b/c.md",
        "d/b/d/e.md",
        "d/b/f/g.md",
        "d/h/i/j.md",
        "d/h/k.md",
    ];
    for file in files {
        repo.write(file, "");
    }
    repo.write("d/h/i/skip.txt", "");
    repo.write("elsewhere/x.md", "");

    let listed = list(&repo);

    let paths: Vec<_> = listed.files[0].iter().map(|(path, ..)| path).collect();
    assert_eq!(paths, files.iter().collect::<Vec<_>>());
    assert!(!listed.is_cut);
}

fn fifo(path: &Path) {
    let made = Command::new("mkfifo").arg(path).status().expect("mkfifo");
    assert!(made.success());
}

#[test]
fn a_document_is_there_when_it_could_be_read() {
    let documents: String = [
        "there", "missing", "folder", "pipe", "broken", "outside", "big",
    ]
    .iter()
    .map(|name| format!("[[artifacts]]\nid = \"{name}\"\npath = \"d/{name}\"\nkind = \"doc\"\n"))
    .collect();
    let repo = with_profile(&documents);
    let outside = scratch_dir();
    outside.write("secret.md", "secret");
    let dir = repo.path().join("d");
    fs::create_dir_all(dir.join("folder")).expect("folder");
    repo.write("d/there", "");
    fifo(&dir.join("pipe"));
    symlink("nowhere", dir.join("broken")).expect("link");
    symlink(outside.path().join("secret.md"), dir.join("outside")).expect("link");
    let big = fs::File::create(dir.join("big")).expect("created");
    big.set_len(MAX_FILE_BYTES + 1).expect("sparse");

    let (listed, log) = logged(|| list(&repo));

    let there: Vec<_> = listed
        .files
        .iter()
        .flatten()
        .filter(|(_, exists, _)| *exists)
        .map(|(path, ..)| path.as_str())
        .collect();
    // The one that leads outside cannot be opened: listed, as any file that cannot be read.
    assert_eq!(there, ["d/there", "d/outside", "d/big"]);
    assert_eq!(log.matches("could not be read").count(), 1, "{log}");
    assert!(log.contains("count=1"), "{log}");
}
