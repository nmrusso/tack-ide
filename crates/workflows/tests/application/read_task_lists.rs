use test_support::logged;
use workflows::{ReadTaskListsQuery, TaskListFile, TaskState, WorkflowError};

use crate::fakes::{Fixture, PROFILE, ROOT, with_profile};

const PLAN: &str = ".CHANGELOG/ABC-1/PLAN.md";

fn query(files: &[(&str, &str)]) -> ReadTaskListsQuery {
    ReadTaskListsQuery {
        root: ROOT.to_owned(),
        branch: Some("ABC-1".to_owned()),
        session_name: None,
        feature: None,
        files: files
            .iter()
            .map(|(artifact, path)| TaskListFile {
                artifact_id: (*artifact).to_owned(),
                path: (*path).to_owned(),
            })
            .collect(),
        ticket: None,
    }
}

/// `PROFILE` with a glob of task lists.
fn with_checklists() -> Fixture {
    let fixture = with_profile();
    fixture.source.set(
        ROOT,
        &format!(
            "{PROFILE}\n[[artifacts]]\nid = \"checklists\"\nglob = \".CHANGELOG/{{ticket}}/*.tasks.md\"\nkind = \"tasks\"\n"
        ),
    );
    fixture
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_the_tasks_with_their_state_and_nesting() {
    let fixture = with_profile();
    fixture.files.write(
        ROOT,
        PLAN,
        "## Tasks\n- [x] T1\n- [>] T2\n  - [ ] T2.a\n- [!] T3\n",
    );
    let answer = fixture
        .handlers
        .read_task_lists
        .handle(query(&[("plan", PLAN)]))
        .expect("read");
    assert!(!answer.is_cut);
    assert_eq!(answer.lists.len(), 1);
    let list = &answer.lists[0];
    assert_eq!(list.artifact_id, "plan");
    assert_eq!(list.path, PLAN);
    assert!(list.exists && !list.is_cut);
    assert_eq!((list.progress.done, list.progress.total), (1, 4));
    assert_eq!(list.progress.blocked, 1);
    assert_eq!(list.progress.current.as_deref(), Some("T2"));
    let tasks: Vec<_> = list
        .tasks
        .iter()
        .map(|task| (task.text.as_str(), task.state, task.depth, task.line))
        .collect();
    assert_eq!(
        tasks,
        vec![
            ("T1", TaskState::Done, 0, 2),
            ("T2", TaskState::InProgress, 0, 3),
            ("T2.a", TaskState::Pending, 1, 4),
            ("T3", TaskState::Blocked, 0, 5),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_several_lists_in_the_order_asked_for() {
    let fixture = with_checklists();
    fixture.files.write(ROOT, PLAN, "- [x] a\n");
    fixture
        .files
        .write(ROOT, ".CHANGELOG/ABC-1/qa.tasks.md", "- [x] a\n- [ ] b\n");
    let answer = fixture
        .handlers
        .read_task_lists
        .handle(query(&[
            ("checklists", ".CHANGELOG/ABC-1/qa.tasks.md"),
            ("plan", PLAN),
        ]))
        .expect("read");
    let read: Vec<_> = answer
        .lists
        .iter()
        .map(|list| (list.artifact_id.as_str(), list.progress.total))
        .collect();
    assert_eq!(read, vec![("checklists", 2), ("plan", 1)]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_ticket_is_worked_out_once_for_all_of_them() {
    let fixture = with_checklists();
    let files: Vec<String> = (0..5)
        .map(|n| format!(".CHANGELOG/ABC-1/{n}.tasks.md"))
        .collect();
    fixture.files.write_all(ROOT, files.clone(), "- [ ] a\n");
    fixture.git.changed(ROOT, &[files[0].as_str()]);
    let asked: Vec<_> = files
        .iter()
        .map(|file| ("checklists", file.as_str()))
        .collect();
    let mut query = query(&asked);
    query.branch = Some("topic".to_owned());

    let answer = fixture
        .handlers
        .read_task_lists
        .handle(query)
        .expect("read");

    assert_eq!(answer.lists.len(), 5);
    assert_eq!(fixture.git.changed_asked(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_plan_not_written_yet_is_empty() {
    let fixture = with_profile();
    let answer = fixture
        .handlers
        .read_task_lists
        .handle(query(&[("plan", PLAN)]))
        .expect("read");
    let list = &answer.lists[0];
    assert!(!list.exists && !list.is_cut);
    assert_eq!(list.progress.total, 0);
    assert!(list.tasks.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_that_is_not_its_artifacts_is_left_out_without_failing_the_others() {
    let fixture = with_checklists();
    fixture.files.write(ROOT, PLAN, "- [x] a\n");
    let wrong = [
        ("nope", PLAN),
        ("feature", ".CHANGELOG/ABC-1/feature.md"),
        ("plan", ".CHANGELOG/ABC-1/other.md"),
        ("checklists", PLAN),
        ("checklists", "../x.tasks.md"),
    ];
    let mut asked = wrong.to_vec();
    asked.push(("plan", PLAN));

    let (answer, log) = logged(|| fixture.handlers.read_task_lists.handle(query(&asked)));

    let answer = answer.expect("read");
    let read: Vec<_> = answer.lists.iter().map(|list| list.path.as_str()).collect();
    assert_eq!(read, vec![PLAN]);
    assert!(!answer.is_cut, "refused, not cut");
    assert_eq!(fixture.files.reads(), vec![PLAN.to_owned()]);
    assert_eq!(log.matches("could not be read").count(), 1, "{log}");
    assert!(log.contains("count=5"), "{log}");
    assert!(log.contains("no artifact `nope`"), "{log}");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_ticket_no_plan_is_read() {
    let fixture = with_profile();
    fixture.files.write(ROOT, PLAN, "- [x] a\n");
    let mut main = query(&[("plan", PLAN)]);
    main.branch = Some("main".to_owned());
    let answer = fixture.handlers.read_task_lists.handle(main).expect("read");
    assert!(answer.lists.is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn needs_a_profile() {
    let fixture = crate::fakes::fixture();
    assert!(matches!(
        fixture
            .handlers
            .read_task_lists
            .handle(query(&[("plan", PLAN)])),
        Err(WorkflowError::NoProfile)
    ));
}
