use runs::{
    CapturePreviewCommand, MessageDeliveryView, OpenPreviewCommand, PreviewAnnotationView,
    PreviewRectView, RunError, SendPreviewAnnotationsCommand, SnapshotAreaView,
};

use crate::fakes::{Fixture, WORKTREE, fixture};

/// A snapshot the app saved; its path.
fn snapshot(fixture: &Fixture) -> String {
    let preview = fixture
        .handlers
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: Some(WORKTREE.to_owned()),
            run_id: None,
            url: Some("http://localhost:5173/".to_owned()),
            bounds: PreviewRectView {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            visible: true,
        })
        .expect("opened");
    fixture
        .handlers
        .capture_preview
        .handle(CapturePreviewCommand {
            preview_id: preview.id,
            area: SnapshotAreaView::Visible,
        })
        .expect("captured")
        .path
}

fn annotation(image: Option<String>, note: &str) -> PreviewAnnotationView {
    PreviewAnnotationView {
        image_path: image,
        url: Some("http://localhost:5173/settings".to_owned()),
        selector: Some("main > button.primary".to_owned()),
        width: Some(120),
        height: Some(32),
        source: Some("src/App.tsx:31:7".to_owned()),
        note: Some(note.to_owned()),
    }
}

fn send(
    fixture: &Fixture,
    subagent: Option<&str>,
    annotations: Vec<PreviewAnnotationView>,
) -> Result<runs::AnnotationsSentView, RunError> {
    fixture
        .handlers
        .send_preview_annotations
        .handle(SendPreviewAnnotationsCommand {
            session_id: fixture.session.to_string(),
            subagent_id: subagent.map(str::to_owned),
            worktree: Some(WORKTREE.to_owned()),
            annotations,
            note: None,
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn annotations_are_typed_into_the_session_s_prompt_with_their_snapshots() {
    let fixture = fixture();
    let image = snapshot(&fixture);

    let sent = send(
        &fixture,
        None,
        vec![annotation(Some(image.clone()), "make it red")],
    )
    .expect("sent");

    assert_eq!(sent.delivery, MessageDeliveryView::Delivered);
    let typed = fixture.prompt.typed.lock().unwrap().clone();
    assert_eq!(typed.len(), 1);
    assert_eq!(typed[0].0, fixture.session);
    assert_eq!(typed[0].1, sent.message);
    assert!(
        sent.message.contains(&format!("\n{image}\n")),
        "{}",
        sent.message
    );
    assert!(
        sent.message
            .contains("Element: `main > button.primary` (120×32 px)")
    );
    assert!(sent.message.contains("Note: make it red"));
    assert!(sent.message.contains("Worktree: /work/app"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_subagent_s_annotations_go_to_its_session_naming_it() {
    let fixture = fixture();

    let sent = send(&fixture, Some("a1b2"), vec![annotation(None, "too wide")]).expect("sent");

    assert!(sent.message.contains(
        "This is about the work of subagent ui-feature-builder (\"Build the run panel\", id a1b2) \
         in worktree /work/app"
    ));
    assert_eq!(fixture.prompt.typed.lock().unwrap()[0].0, fixture.session);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn only_snapshots_the_app_saved_are_sent() {
    let fixture = fixture();

    let sent = send(
        &fixture,
        None,
        vec![annotation(
            Some("/home/user/.ssh/id_rsa.png".to_owned()),
            "x",
        )],
    );

    assert!(matches!(sent, Err(RunError::NotASnapshot(_))));
    assert!(fixture.prompt.typed.lock().unwrap().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn nothing_to_send_and_a_busy_session_are_reported() {
    let fixture = fixture();
    assert!(matches!(
        send(&fixture, None, Vec::new()),
        Err(RunError::NothingToSend)
    ));

    *fixture.prompt.refuse.lock().unwrap() = Some("its CLI exited".to_owned());
    assert!(matches!(
        send(&fixture, None, vec![annotation(None, "x")]),
        Err(RunError::SessionUnavailable(_))
    ));
}
