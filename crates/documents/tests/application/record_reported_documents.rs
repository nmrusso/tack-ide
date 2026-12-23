use documents::{DocumentKindView, DocumentOriginView};
use test_support::abs_path;

use crate::fakes::{CWD, fixture, spelled};

#[test]
fn a_written_document_is_listed_once_the_newest_first_wherever_it_is() {
    let mut fixture = fixture();
    for path in ["/work/app/plan.md", "/elsewhere/shot.png"] {
        fixture.files.file(path);
        fixture.tool("Write", path, None);
    }
    fixture.tool("Edit", "/work/app/plan.md", None);

    assert_eq!(
        fixture.paths(),
        spelled(&["/work/app/plan.md", "/elsewhere/shot.png"])
    );
    let first = &fixture.list()[0];
    assert_eq!(first.name, "plan.md");
    assert_eq!(first.folder, spelled(&[CWD])[0]);
    assert_eq!(first.kind, DocumentKindView::Markdown);
    assert_eq!(first.origin, DocumentOriginView::Written);
    assert!(!first.missing);
    assert_eq!(
        fixture.added(),
        [
            vec![abs_path("/work/app/plan.md")],
            vec![abs_path("/elsewhere/shot.png")],
            vec![]
        ],
        "a document it had is not a new one"
    );
}

#[test]
fn source_code_configuration_and_files_only_read_are_not_listed() {
    let mut fixture = fixture();
    for path in ["/work/app/main.rs", "/work/app/ci.yaml", "/work/app/a.md"] {
        fixture.files.file(path);
    }
    fixture.tool("Write", "/work/app/main.rs", None);
    fixture.tool("Write", "/work/app/ci.yaml", None);
    fixture.tool("Read", "/work/app/a.md", None);

    assert!(fixture.paths().is_empty());
    assert!(fixture.added().is_empty());
}

#[test]
fn a_document_a_subagent_writes_is_its_sessions() {
    let fixture = fixture();
    fixture.files.file("/tmp/report.pdf");
    fixture.tool("Write", "/tmp/report.pdf", Some("a1"));

    assert_eq!(fixture.paths(), spelled(&["/tmp/report.pdf"]));
    assert_eq!(fixture.list()[0].kind, DocumentKindView::System);
}

#[test]
fn an_answer_lists_the_documents_it_names_that_are_there() {
    let mut fixture = fixture();
    for path in [
        "/tmp/my shot.png",
        "/home/ana/shots/b.png",
        "/work/app/docs/plan.md",
        "/work/app/src/main.rs",
    ] {
        fixture.files.file(path);
    }

    let shot = spelled(&["/tmp/my shot.png"]).remove(0);
    fixture.answer(
        CWD,
        &format!(
            "See `{shot}`, [the other](~/shots/b.png) and docs/plan.md:3. I changed src/main.rs; \
             /tmp/gone.png is not there."
        ),
    );

    let expected = [
        "/tmp/my shot.png",
        "/home/ana/shots/b.png",
        "/work/app/docs/plan.md",
    ];
    assert_eq!(
        fixture.paths(),
        spelled(&expected),
        "as the answer has them"
    );
    assert_eq!(fixture.list()[0].origin, DocumentOriginView::Named);
    assert_eq!(
        fixture.added(),
        [expected.map(abs_path).to_vec()],
        "one change for the whole answer"
    );
}

#[test]
fn a_relative_path_is_where_its_agent_works() {
    let fixture = fixture();
    for path in [
        "/work/app/plan.md",
        "/work/tree/plan.md",
        "/work/agent/plan.md",
    ] {
        fixture.files.file(path);
    }
    fixture
        .sessions
        .subagents
        .lock()
        .expect("lock")
        .insert("a1".to_owned(), abs_path("/work/agent"));

    fixture.subagent_answer("a1", Some("Explore"), "Wrote plan.md");
    fixture.answer("/work/tree", "Wrote plan.md");
    fixture.codex_answer("/gone", "Wrote plan.md");

    assert_eq!(
        fixture.paths(),
        spelled(&[
            "/work/app/plan.md",
            "/work/tree/plan.md",
            "/work/agent/plan.md"
        ])
    );
}

#[test]
fn the_agent_that_compacts_a_conversation_names_nothing() {
    let fixture = fixture();
    fixture.files.file("/tmp/a.png");
    let answer = format!("Summary: `{}`", spelled(&["/tmp/a.png"])[0]);

    fixture.subagent_answer("a1", None, &answer);
    fixture.subagent_answer("a1", Some(""), &answer);

    assert!(fixture.paths().is_empty());
}

#[test]
fn a_document_behind_a_link_is_listed_where_it_really_is() {
    let fixture = fixture();
    fixture.files.file("/data/shot.png");
    fixture.files.put(
        "/work/app/latest.png",
        crate::fakes::Node::Link("/data/shot.png"),
    );

    fixture.answer(CWD, "See latest.png");

    assert_eq!(fixture.paths(), spelled(&["/data/shot.png"]));
}

#[test]
fn a_link_to_something_that_is_no_document_is_not_listed() {
    let fixture = fixture();
    fixture.files.file("/home/ana/.ssh/id_ed25519");
    fixture.files.put(
        "/work/app/shot.png",
        crate::fakes::Node::Link("/home/ana/.ssh/id_ed25519"),
    );

    fixture.answer(CWD, "See shot.png");

    assert!(fixture.paths().is_empty());
}

#[test]
fn a_network_path_is_never_asked_about() {
    let fixture = fixture();
    fixture.answer(
        CWD,
        "See `//host/share/a.png`, `\\\\host\\share\\b.png`, file://host/c.png",
    );
    fixture.tool("Write", "/work/app/main.rs", None);

    let asked = fixture.files.asked.lock().expect("lock");
    assert!(asked.is_empty(), "{asked:?}");
}

#[test]
fn a_session_that_is_not_open_records_nothing() {
    let fixture = fixture();
    fixture.files.file("/tmp/a.md");
    fixture.sessions.close(fixture.session);
    fixture.tool("Write", "/tmp/a.md", None);
    assert!(fixture.paths().is_empty());
}
