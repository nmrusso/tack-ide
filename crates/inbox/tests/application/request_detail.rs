//! What a request shows of the tool input an allow approves, and what it says it left out.

use inbox::{
    ListPendingRequestsQuery, NotebookEditModeView, PendingRequestView, RequestDetailView,
};
use serde_json::{Value, json};

use crate::fakes::{asked, inbox, plan_input, question_input, session};

fn shown(tool_name: &str, tool_input: Value) -> PendingRequestView {
    let inbox = inbox();
    inbox.record(asked(session(), "r-1", 1_000, tool_name, tool_input, None));
    inbox
        .handlers
        .list_pending_requests
        .handle(ListPendingRequestsQuery {})
        .remove(0)
}

/// A full input of every tool the inbox shows typed.
fn typed_tools() -> Vec<(&'static str, Value)> {
    vec![
        (
            "Bash",
            json!({
                "command": "./build.sh",
                "description": "Build",
                "dangerouslyDisableSandbox": true,
                "run_in_background": true
            }),
        ),
        (
            "Edit",
            json!({ "file_path": "/w/a.rs", "old_string": "a", "new_string": "b", "replace_all": true }),
        ),
        ("Write", json!({ "file_path": "/w/a.rs", "content": "a" })),
        ("Read", json!({ "file_path": "/w/a.rs" })),
        (
            "NotebookEdit",
            json!({
                "notebook_path": "/w/nb.ipynb",
                "cell_id": "c1",
                "cell_type": "code",
                "edit_mode": "insert",
                "new_source": "print(1)"
            }),
        ),
        (
            "WebFetch",
            json!({ "url": "https://example.com", "prompt": "Sum it up" }),
        ),
        ("WebSearch", json!({ "query": "rust" })),
        ("AskUserQuestion", question_input()),
        ("ExitPlanMode", plan_input()),
    ]
}

#[test]
fn an_input_whose_every_field_is_shown_leaves_nothing_out() {
    for (tool, input) in typed_tools() {
        let request = shown(tool, input);

        assert_ne!(request.detail, RequestDetailView::Other, "{tool}");
        assert_eq!(request.unshown_fields, Vec::<String>::new(), "{tool}");
    }
}

#[test]
fn a_field_no_typed_tool_knows_is_reported() {
    for (tool, mut input) in typed_tools() {
        input["fromANewerCli"] = json!({ "nested": true });

        let request = shown(tool, input);

        assert_ne!(request.detail, RequestDetailView::Other, "{tool}");
        assert_eq!(request.unshown_fields, ["fromANewerCli"], "{tool}");
        assert!(request.tool_input_json.contains("fromANewerCli"), "{tool}");
    }
}

#[test]
fn a_command_says_when_it_leaves_the_sandbox_or_runs_in_the_background() {
    let plain = shown("Bash", json!({ "command": "./build.sh" }));
    let flagged = shown(
        "Bash",
        json!({
            "command": "./build.sh",
            "dangerouslyDisableSandbox": true,
            "run_in_background": true,
            "timeout": 600_000
        }),
    );

    assert_eq!(
        plain.detail,
        RequestDetailView::Command {
            command: "./build.sh".to_owned(),
            description: None,
            sandbox_disabled: false,
            run_in_background: false,
        }
    );
    assert_eq!(
        flagged.detail,
        RequestDetailView::Command {
            command: "./build.sh".to_owned(),
            description: None,
            sandbox_disabled: true,
            run_in_background: true,
        }
    );
    assert_eq!(flagged.unshown_fields, ["timeout"]);
}

#[test]
fn a_notebook_edit_carries_its_cell_its_mode_and_its_source() {
    let request = shown(
        "NotebookEdit",
        json!({
            "notebook_path": "/w/nb.ipynb",
            "cell_id": "c1",
            "cell_type": "markdown",
            "edit_mode": "insert",
            "new_source": "# Title"
        }),
    );

    assert_eq!(
        request.detail,
        RequestDetailView::NotebookEdit {
            file_path: "/w/nb.ipynb".to_owned(),
            cell_id: Some("c1".to_owned()),
            cell_type: Some("markdown".to_owned()),
            edit_mode: Some(NotebookEditModeView::Insert),
            new_source: "# Title".to_owned(),
        }
    );
}

#[test]
fn a_notebook_edit_without_a_mode_replaces_and_an_unknown_mode_is_reported() {
    let mode_of = |input: Value| {
        let request = shown("NotebookEdit", input);
        let RequestDetailView::NotebookEdit { edit_mode, .. } = request.detail else {
            panic!("{:?}", request.detail);
        };
        (edit_mode, request.unshown_fields)
    };
    let input =
        |mode: &str| json!({ "notebook_path": "/w/nb.ipynb", "new_source": "", "edit_mode": mode });

    assert_eq!(
        mode_of(json!({ "notebook_path": "/w/nb.ipynb", "new_source": "x" })),
        (Some(NotebookEditModeView::Replace), vec![])
    );
    assert_eq!(
        mode_of(input("delete")),
        (Some(NotebookEditModeView::Delete), vec![])
    );
    assert_eq!(
        mode_of(input("truncate")),
        (None, vec!["edit_mode".to_owned()])
    );
}

#[test]
fn a_value_of_another_type_than_the_detail_shows_is_reported() {
    let request = shown(
        "Bash",
        json!({ "command": "ls", "description": ["a"], "dangerouslyDisableSandbox": "true" }),
    );

    assert_eq!(
        request.unshown_fields,
        ["dangerouslyDisableSandbox", "description"]
    );
}

#[test]
fn what_a_question_leaves_out_is_named_by_its_place() {
    let request = shown(
        "AskUserQuestion",
        json!({ "questions": [
            {
                "question": "Which?",
                "options": [{ "label": "A", "preview": "<b>a</b>" }, { "description": "no label" }],
                "multiSelect": false
            },
            "not a question"
        ] }),
    );

    assert_eq!(
        request.unshown_fields,
        [
            "questions[0].options[0].preview",
            "questions[0].options[1]",
            "questions[1]"
        ]
    );
}

#[test]
fn an_input_shown_whole_reports_nothing() {
    for (tool, input) in [
        ("mcp__db__query", json!({ "sql": "select 1" })),
        ("Bash", json!({ "script": "ls" })),
        ("AskUserQuestion", json!(["Which?"])),
    ] {
        let request = shown(tool, input);

        assert_eq!(request.detail, RequestDetailView::Other, "{tool}");
        assert_eq!(request.unshown_fields, Vec::<String>::new(), "{tool}");
    }
}
