//! A repository writes its own profile and files: what one answer reads and keeps is bounded
//! whatever they hold, and the answer says when something was left out (`MAX_*`).

use std::fmt::Write as _;

use test_support::logged;
use workflows::{
    ListArtifactsQuery, ListPlansAcrossWorktreesQuery, MAX_CURRENT_TASK_CHARS, MAX_FILE_BYTES,
    MAX_FILES, MAX_PATH_BYTES, MAX_READ_BYTES, MAX_TASK_TEXT_CHARS, MAX_TASKS, MAX_TASKS_PER_FILE,
    ReadTaskListsQuery, TaskListFile,
};

use crate::fakes::{Fixture, ROOT, fixture};

/// A profile of artifacts `(id, "path" or "glob", pattern, kind)`.
fn profile(artifacts: &[(&str, &str, &str, &str)]) -> String {
    let mut text = "version = 1\n[workflow]\nname = \"P\"\n".to_owned();
    for (id, key, pattern, kind) in artifacts {
        writeln!(
            text,
            "[[artifacts]]\nid = \"{id}\"\n{key} = \"{pattern}\"\nkind = \"{kind}\""
        )
        .expect("written");
    }
    text
}

fn with(artifacts: &[(&str, &str, &str, &str)]) -> Fixture {
    let fixture = fixture();
    fixture.source.set(ROOT, &profile(artifacts));
    fixture
}

/// `count` file names in `dir`, in order.
fn names(dir: &str, count: usize) -> Vec<String> {
    (0..count).map(|n| format!("{dir}/{n:05}.md")).collect()
}

fn list() -> ListArtifactsQuery {
    ListArtifactsQuery {
        root: ROOT.to_owned(),
        branch: Some("main".to_owned()),
        session_name: None,
        feature: None,
        ticket: None,
    }
}

fn plans() -> ListPlansAcrossWorktreesQuery {
    ListPlansAcrossWorktreesQuery {
        root: ROOT.to_owned(),
    }
}

fn task_lists(files: &[String]) -> ReadTaskListsQuery {
    ReadTaskListsQuery {
        root: ROOT.to_owned(),
        branch: Some("main".to_owned()),
        session_name: None,
        feature: None,
        files: files
            .iter()
            .map(|path| TaskListFile {
                artifact_id: "t".to_owned(),
                path: path.clone(),
            })
            .collect(),
        ticket: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_huge_current_task_behind_many_links_is_kept_short() {
    let fixture = with(&[("t", "glob", "p/*", "tasks")]);
    let huge = format!("- [>] {}", "ñ".repeat(500_000));
    fixture.files.write_all(ROOT, names("p", 60), &huge);

    let listing = fixture
        .handlers
        .list_artifacts
        .handle(list())
        .expect("listed");
    let index = fixture
        .handlers
        .list_plans_across_worktrees
        .handle(plans())
        .expect("listed");

    let listed = listing.artifacts[0]
        .files
        .iter()
        .map(|file| file.progress.as_ref().expect("progress"));
    let planned = index.plans.iter().map(|plan| &plan.progress);
    let texts: Vec<&str> = listed
        .chain(planned)
        .map(|progress| progress.current.as_deref().expect("current"))
        .collect();
    assert_eq!(texts.len(), 120);
    for text in texts {
        assert_eq!(text.chars().count(), MAX_CURRENT_TASK_CHARS);
        assert!(text.starts_with("ññ") && text.ends_with("ñ…"), "{text}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn many_artifacts_over_one_folder_share_the_number_of_files() {
    let ids: Vec<String> = (0..40).map(|n| format!("a{n}")).collect();
    let mut artifacts: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), "glob", "d/**", "doc"))
        .collect();
    artifacts.push(("plan", "path", "PLAN.md", "tasks"));
    let fixture = with(&artifacts);
    fixture.files.write_all(ROOT, names("d", 1_000), "");
    fixture.files.write(ROOT, "PLAN.md", "- [x] a\n");

    let listing = fixture
        .handlers
        .list_artifacts
        .handle(list())
        .expect("listed");

    let globbed: usize = listing.artifacts[..40]
        .iter()
        .map(|artifact| artifact.files.len())
        .sum();
    assert_eq!(globbed, MAX_FILES);
    assert!(listing.is_cut);
    assert_eq!(listing.artifacts[0].files.len(), 1_000);
    assert!(
        fixture.files.listings().len() < 40,
        "no folder is walked once there is no room"
    );
    // A `path` artifact has its one entry whatever the globs took.
    let plan = &listing.artifacts[40].files;
    assert_eq!(plan.len(), 1);
    assert!(plan[0].progress.is_some());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_paths_of_one_listing_are_bounded_in_bytes() {
    let fixture = with(&[("a", "glob", "d/**", "doc"), ("b", "glob", "d/**", "doc")]);
    let dir = format!("d/{}", vec!["x".repeat(250); 8].join("/"));
    fixture.files.write_all(ROOT, names(&dir, 1_500), "");

    let listing = fixture
        .handlers
        .list_artifacts
        .handle(list())
        .expect("listed");

    let files = listing.artifacts.iter().flat_map(|a| &a.files);
    let bytes: usize = files.map(|file| file.path.len()).sum();
    assert!(bytes <= MAX_PATH_BYTES, "{bytes} bytes");
    assert_eq!(listing.artifacts[0].files.len(), 1_500);
    assert!(listing.is_cut);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_text_read_for_one_listing_is_bounded() {
    let fixture = with(&[
        ("t", "glob", "p/*", "tasks"),
        ("plan", "path", "PLAN.md", "tasks"),
    ]);
    let file_bytes = usize::try_from(MAX_FILE_BYTES).expect("fits");
    let full = format!("- [ ] {}", "x".repeat(file_bytes - 6));
    fixture.files.write_all(ROOT, names("p", 40), &full);

    let listing = fixture
        .handlers
        .list_artifacts
        .handle(list())
        .expect("listed");

    let files = &listing.artifacts[0].files;
    let read = files.iter().filter(|file| file.progress.is_some()).count();
    assert_eq!(read as u64, MAX_READ_BYTES / MAX_FILE_BYTES);
    assert_eq!(fixture.files.reads().len(), read);
    assert!(listing.is_cut);
    assert_eq!(files.len(), 40, "the others are listed without progress");
    assert!(files.iter().all(|file| file.exists));
    assert!(
        !listing.artifacts[1].files[0].exists,
        "a plan not written yet is not said to be there"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn documents_are_listed_without_reading_them() {
    let fixture = with(&[
        ("docs", "glob", "d/*", "doc"),
        ("readme", "path", "README.md", "doc"),
    ]);
    fixture.files.write_all(ROOT, names("d", 3), "# Doc");

    let listing = fixture
        .handlers
        .list_artifacts
        .handle(list())
        .expect("listed");

    assert!(listing.artifacts[0].files.iter().all(|file| file.exists));
    assert!(!listing.artifacts[1].files[0].exists);
    assert!(fixture.files.reads().is_empty());
    assert!(!listing.is_cut);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_plans_of_many_worktrees_share_one_budget() {
    let fixture = with(&[("t", "path", "p/{ticket}/PLAN.md", "tasks")]);
    fixture.git.worktree(ROOT, Some("main"));
    for tree in 0..25 {
        let root = format!("/trees/{tree}");
        fixture.git.worktree(&root, Some("topic"));
        let plans = (0..1_000).map(|n| format!("p/T{tree}-{n}/PLAN.md"));
        fixture.files.write_all(&root, plans, "- [ ] a\n");
    }

    let index = fixture
        .handlers
        .list_plans_across_worktrees
        .handle(plans())
        .expect("listed");

    assert_eq!(index.plans.len(), MAX_FILES);
    assert!(index.is_cut);
    assert_eq!(fixture.files.reads().len(), MAX_FILES);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn copies_of_a_plan_count_once_until_too_many_entries_were_looked_at() {
    let fixture = with(&[("t", "path", "p/{ticket}/PLAN.md", "tasks")]);
    let written = (0..1_000).map(|n| format!("p/T-{n}/PLAN.md"));
    fixture.files.write_all(ROOT, written, "- [ ] a\n");
    fixture.git.worktree(ROOT, Some("main"));
    let add_trees = |range: std::ops::Range<usize>| {
        for tree in range {
            let root = format!("/trees/{tree}");
            fixture.git.worktree(&root, Some("topic"));
            fixture.files.share(&root, ROOT);
        }
    };
    let index = || {
        fixture
            .handlers
            .list_plans_across_worktrees
            .handle(plans())
            .expect("listed")
    };

    add_trees(0..50);
    let few = index();
    assert_eq!((few.plans.len(), few.is_cut), (1_000, false));

    add_trees(50..250);
    let many = index();
    assert_eq!((many.plans.len(), many.is_cut), (1_000, true));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_with_very_many_tasks_keeps_the_first_ones_and_says_so() {
    let fixture = with(&[("t", "glob", "p/*", "tasks")]);
    let files = names("p", 2);
    fixture
        .files
        .write(ROOT, &files[0], &"- [x] done\n".repeat(60_000));
    fixture.files.write(
        ROOT,
        &files[1],
        &format!("- [ ] {}\n- [ ] short\n", "é".repeat(9_000)),
    );

    let answer = fixture
        .handlers
        .read_task_lists
        .handle(task_lists(&files))
        .expect("read");

    let [many, long] = &answer.lists[..] else {
        panic!("two lists: {}", answer.lists.len());
    };
    assert_eq!(many.tasks.len(), MAX_TASKS_PER_FILE);
    assert_eq!((many.progress.done, many.progress.total), (60_000, 60_000));
    assert!(many.is_cut);
    let text = &long.tasks[0].text;
    assert_eq!(text.chars().count(), MAX_TASK_TEXT_CHARS);
    assert!(text.ends_with("é…"));
    assert_eq!(long.tasks[1].text, "short");
    assert!(long.is_cut);
    assert!(!answer.is_cut, "only the shared budget cuts the answer");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_lists_of_one_answer_share_the_number_of_tasks() {
    let fixture = with(&[("t", "glob", "p/*", "tasks")]);
    let full = MAX_TASKS / MAX_TASKS_PER_FILE;
    let files = names("p", full + 3);
    let text = "- [ ] a\n".repeat(MAX_TASKS_PER_FILE);
    fixture.files.write_all(ROOT, files.clone(), &text);

    let within = fixture
        .handlers
        .read_task_lists
        .handle(task_lists(&files[..full]))
        .expect("read");
    let over = fixture
        .handlers
        .read_task_lists
        .handle(task_lists(&files))
        .expect("read");

    assert!(!within.is_cut && within.lists.iter().all(|list| !list.is_cut));
    let kept: usize = over.lists.iter().map(|list| list.tasks.len()).sum();
    assert_eq!(kept, MAX_TASKS);
    assert!(over.is_cut);
    // The lists left without tasks still have their progress, and say they were cut.
    assert_eq!(over.lists.len(), files.len());
    for list in &over.lists[full..] {
        assert!(list.is_cut && list.tasks.is_empty());
        assert_eq!(list.progress.total as usize, MAX_TASKS_PER_FILE);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_lists_of_one_answer_share_the_text_read_and_their_number() {
    let fixture = with(&[("t", "glob", "p/*", "tasks")]);
    let file_bytes = usize::try_from(MAX_FILE_BYTES).expect("fits");
    let files = names("p", 40);
    let full = format!("- [ ] {}", "x".repeat(file_bytes - 6));
    fixture.files.write_all(ROOT, files.clone(), &full);

    let answer = fixture
        .handlers
        .read_task_lists
        .handle(task_lists(&files))
        .expect("read");
    assert_eq!(answer.lists.len(), 32);
    assert!(answer.is_cut);

    let repeated = vec!["p/none.md".to_owned(); MAX_FILES + 10];
    let answer = fixture
        .handlers
        .read_task_lists
        .handle(task_lists(&repeated))
        .expect("read");
    assert_eq!(answer.lists.len(), MAX_FILES);
    assert!(answer.is_cut);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn what_cannot_be_read_is_logged_once_per_listing() {
    let fixture = with(&[
        ("a", "glob", "p/*", "tasks"),
        ("b", "glob", "p/*", "tasks"),
        ("c", "glob", "p/*", "doc"),
    ]);
    let files = names("p", 10);
    fixture.files.write_all(ROOT, files.clone(), "- [ ] a\n");
    for file in &files[..4] {
        fixture.files.make_unreadable(file);
    }

    let (listing, log) = logged(|| fixture.handlers.list_artifacts.handle(list()));
    let listing = listing.expect("listed");
    assert!(!listing.is_cut);
    for artifact in &listing.artifacts {
        assert_eq!(artifact.files.len(), 10);
        assert!(artifact.files.iter().all(|file| file.exists));
    }
    assert_eq!(log.lines().count(), 1, "{log}");
    assert!(log.contains("count=12"), "{log}");
    assert!(log.contains("p/00000.md"), "{log}");
    assert!(log.contains("permission denied"), "{log}");

    let (index, log) = logged(|| fixture.handlers.list_plans_across_worktrees.handle(plans()));
    assert_eq!(index.expect("listed").plans.len(), 12);
    assert_eq!(log.lines().count(), 1, "{log}");
    assert!(log.contains("count=8"), "{log}");
}
