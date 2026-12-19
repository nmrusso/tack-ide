use workflows::{ListArtifactsQuery, ReadPlanProgressQuery, WorkflowError};

use crate::fakes::{Fixture, ROOT, fixture, with_profile};

const TWO_GLOBS: &str = r#"
version = 1
[workflow]
name = "Two"
[[artifacts]]
id = "docs"
glob = "docs/*.md"
kind = "doc"
[[artifacts]]
id = "first"
glob = "plans/*.md"
kind = "tasks"
[[artifacts]]
id = "second"
glob = "more/*.md"
kind = "tasks"
"#;

/// The done and total tasks the badge shows.
fn progress(fixture: &Fixture, branch: &str) -> Option<(u32, u32)> {
    fixture
        .handlers
        .read_plan_progress
        .handle(ReadPlanProgressQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
        })
        .expect("read")
        .map(|progress| (progress.done, progress.total))
}

/// The same from the whole listing: its first task list with a progress.
fn listed_progress(fixture: &Fixture, branch: &str) -> Option<(u32, u32)> {
    fixture
        .handlers
        .list_artifacts
        .handle(ListArtifactsQuery {
            root: ROOT.to_owned(),
            branch: Some(branch.to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("listed")
        .artifacts
        .into_iter()
        .flat_map(|artifact| artifact.files)
        .find_map(|file| file.progress)
        .map(|progress| (progress.done, progress.total))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn gives_the_progress_of_the_tickets_plan() {
    let fixture = with_profile();
    assert_eq!(progress(&fixture, "ABC-1"), None, "no plan yet");
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/PLAN.md", "- [x] a\n- [ ] b\n");
    assert_eq!(progress(&fixture, "ABC-1"), Some((1, 2)));
    assert_eq!(progress(&fixture, "main"), None, "no ticket");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn stops_at_the_first_task_list_that_can_be_read() {
    let fixture = fixture();
    fixture.source.set(ROOT, TWO_GLOBS);
    for n in 0..50 {
        fixture.files.write(ROOT, &format!("docs/{n}.md"), "# Doc");
        fixture
            .files
            .write(ROOT, &format!("more/{n}.md"), "- [x] m\n");
    }
    assert_eq!(progress(&fixture, "main"), Some((1, 1)), "the second glob");
    assert_eq!(fixture.files.reads(), ["more/0.md"]);

    for (name, text) in [("a", "- [x] a\n"), ("b", "- [x] b\n- [ ] b\n"), ("c", "")] {
        fixture.files.write(ROOT, &format!("plans/{name}.md"), text);
    }
    fixture.files.make_unreadable("plans/a.md");
    assert_eq!(progress(&fixture, "main"), Some((1, 2)));
    assert_eq!(
        fixture.files.reads(),
        ["more/0.md", "plans/a.md", "plans/b.md"]
    );
    assert_eq!(
        fixture.files.listings().last(),
        Some(&("plans".to_owned(), Some(1))),
        "nothing after it is listed"
    );
    assert_eq!(
        progress(&fixture, "main"),
        listed_progress(&fixture, "main")
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_profile_it_says_so() {
    let error = fixture()
        .handlers
        .read_plan_progress
        .handle(ReadPlanProgressQuery {
            root: ROOT.to_owned(),
            branch: None,
            session_name: None,
        })
        .expect_err("no profile");
    assert!(matches!(error, WorkflowError::NoProfile), "{error:?}");
}
