use runs::{
    CapturePreviewCommand, CloseAllPreviewsCommand, ClosePreviewCommand, NavigatePreviewCommand,
    OpenPreviewCommand, PickModeView, PreviewEvent, PreviewNavigationView, PreviewPick,
    PreviewRectView, PreviewView, ReadPreviewSnapshotQuery, RecordPreviewPickCommand, RunError,
    SetPreviewBoundsCommand, SetPreviewVisibleCommand, SnapshotAreaView,
    StartPreviewPickingCommand, StartRunCommand, StopPreviewPickingCommand, SuspendPreviewsCommand,
};
use serde_json::json;

use crate::fakes::{Fixture, WORKTREE, fixture, t};

fn rect(width: f64, height: f64) -> PreviewRectView {
    PreviewRectView {
        x: 300.0,
        y: 40.0,
        width,
        height,
    }
}

fn open_url(fixture: &Fixture, url: &str) -> Result<PreviewView, RunError> {
    fixture.handlers.open_preview.handle(OpenPreviewCommand {
        worktree: Some(WORKTREE.to_owned()),
        run_id: None,
        url: Some(url.to_owned()),
        bounds: rect(800.0, 600.0),
        visible: true,
    })
}

fn open(fixture: &Fixture) -> PreviewView {
    open_url(fixture, "http://localhost:5173/").expect("opened")
}

/// A run of `package:dev` whose output announced `http://localhost:5173/`; its id.
fn running_app(fixture: &Fixture) -> String {
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"dev": "vite"}}"#);
    let run = fixture
        .handlers
        .start_run
        .handle(StartRunCommand {
            project_id: fixture.project.to_string(),
            configuration_key: "package:dev".to_owned(),
            worktree: WORKTREE.to_owned(),
            session_id: fixture.session.to_string(),
            subagent_id: None,
            cols: 80,
            rows: 24,
        })
        .expect("started");
    fixture
        .terminals
        .print(&t(1), "Local: http://localhost:5173/\n");
    run.id
}

fn pick(
    fixture: &Fixture,
    preview: &PreviewView,
    payload: serde_json::Value,
) -> Result<(), RunError> {
    fixture
        .handlers
        .record_preview_pick
        .handle(RecordPreviewPickCommand {
            preview_id: preview.id.clone(),
            payload,
        })
}

fn start_picking(fixture: &Fixture, preview: &PreviewView, mode: PickModeView) {
    fixture
        .handlers
        .start_preview_picking
        .handle(StartPreviewPickingCommand {
            preview_id: preview.id.clone(),
            mode,
        })
        .expect("picking");
}

fn element_payload() -> serde_json::Value {
    json!({
        "kind": "element",
        "selector": "main > button.primary",
        "tag": "button",
        "id": "",
        "classes": ["primary", "big"],
        "rect": {"x": 10.5, "y": 20.0, "width": 120.4, "height": 31.6},
        "text": "  Save\n changes ",
        "url": "http://localhost:5173/settings",
        "dpr": 2,
        "source": {"kind": "react18", "value": {"fileName": "src/App.tsx", "lineNumber": 31, "columnNumber": 7}}
    })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_s_preview_opens_on_its_url_with_its_worktree_s_profile() {
    let fixture = fixture();
    let run_id = running_app(&fixture);

    let preview = fixture
        .handlers
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: None,
            run_id: Some(run_id.clone()),
            url: None,
            bounds: rect(800.0, 600.0),
            visible: true,
        })
        .expect("opened");

    assert_eq!(preview.url, "http://localhost:5173/");
    assert_eq!(preview.run_id.as_deref(), Some(run_id.as_str()));
    assert_eq!(preview.worktree.as_deref(), Some(WORKTREE));
    let spec = fixture.host.opened.lock().unwrap()[0].clone();
    assert_eq!(
        spec.profile_dir.display().to_string(),
        "/data/profiles/work/app"
    );
    assert_eq!(spec.bounds.width(), 800.0);
    assert!(spec.visible);
    assert!(!spec.guard.allows_text("http://localhost:1420/"));

    // The same run's preview comes back, moved and shown as asked.
    let again = fixture
        .handlers
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: None,
            run_id: Some(run_id),
            url: None,
            bounds: rect(400.0, 300.0),
            visible: false,
        })
        .expect("opened");
    assert_eq!(again.id, preview.id);
    assert!(!again.visible);
    assert_eq!(fixture.host.opened.lock().unwrap().len(), 1);
    assert_eq!(
        fixture.host.calls()[1..],
        ["bounds 400x300".to_owned(), "visible false".to_owned()]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_preview_only_shows_loopback_pages_never_the_app_itself() {
    let fixture = fixture();
    for url in [
        "https://example.com/",
        "http://localhost:1420/",
        "http://127.0.0.1:1420/index.html",
        "file:///etc/passwd",
    ] {
        assert!(
            matches!(open_url(&fixture, url), Err(RunError::UrlRefused { .. })),
            "{url}"
        );
    }
    assert!(fixture.host.calls().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_without_a_url_has_no_preview_yet() {
    let fixture = fixture();
    fixture
        .sources
        .put("package.json", r#"{"scripts": {"dev": "vite"}}"#);
    let run = fixture
        .handlers
        .start_run
        .handle(StartRunCommand {
            project_id: fixture.project.to_string(),
            configuration_key: "package:dev".to_owned(),
            worktree: WORKTREE.to_owned(),
            session_id: fixture.session.to_string(),
            subagent_id: None,
            cols: 80,
            rows: 24,
        })
        .expect("started");

    let opened = fixture.handlers.open_preview.handle(OpenPreviewCommand {
        worktree: None,
        run_id: Some(run.id),
        url: None,
        bounds: rect(10.0, 10.0),
        visible: true,
    });

    assert!(matches!(opened, Err(RunError::UrlRefused { .. })));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn suspended_previews_hide_and_the_visible_ones_come_back() {
    let fixture = fixture();
    let shown = open(&fixture);
    let hidden = open(&fixture);
    fixture
        .handlers
        .set_preview_visible
        .handle(SetPreviewVisibleCommand {
            preview_id: hidden.id.clone(),
            visible: false,
        })
        .expect("hidden");
    let before = fixture.host.calls().len();

    fixture
        .handlers
        .suspend_previews
        .handle(SuspendPreviewsCommand { suspended: true });
    fixture
        .handlers
        .set_preview_visible
        .handle(SetPreviewVisibleCommand {
            preview_id: hidden.id,
            visible: true,
        })
        .expect("visible, still suspended");
    let while_suspended = open(&fixture);
    fixture
        .handlers
        .suspend_previews
        .handle(SuspendPreviewsCommand { suspended: false });

    assert_eq!(
        fixture.host.calls()[before..],
        [
            "visible false",
            "visible false",
            "visible false",
            "open http://localhost:5173/ false",
            "visible true",
            "visible true",
            "visible true",
        ]
        .map(str::to_owned)
    );
    let _ = (shown, while_suspended);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_preview_moves_and_navigates_on_loopback_only() {
    let fixture = fixture();
    let preview = open(&fixture);
    let navigate = |navigation| {
        fixture
            .handlers
            .navigate_preview
            .handle(NavigatePreviewCommand {
                preview_id: preview.id.clone(),
                navigation,
            })
    };

    fixture
        .handlers
        .set_preview_bounds
        .handle(SetPreviewBoundsCommand {
            preview_id: preview.id.clone(),
            bounds: rect(640.0, 480.0),
        })
        .expect("moved");
    navigate(PreviewNavigationView::Url {
        url: "http://127.0.0.1:5173/settings".to_owned(),
    })
    .expect("navigated");
    navigate(PreviewNavigationView::Back).expect("back");
    navigate(PreviewNavigationView::Forward).expect("forward");
    navigate(PreviewNavigationView::Reload).expect("reload");
    let external = navigate(PreviewNavigationView::Url {
        url: "https://example.com/".to_owned(),
    });

    assert!(matches!(external, Err(RunError::UrlRefused { .. })));
    assert_eq!(
        fixture.host.calls()[1..],
        [
            "bounds 640x480",
            "navigate http://127.0.0.1:5173/settings",
            "back",
            "forward",
            "reload",
        ]
        .map(str::to_owned)
    );
    assert!(matches!(
        fixture
            .handlers
            .set_preview_bounds
            .handle(SetPreviewBoundsCommand {
                preview_id: preview.id.clone(),
                bounds: PreviewRectView {
                    x: f64::NAN,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0
                },
            }),
        Err(RunError::InvalidPick(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_picked_element_is_captured_natively_and_published() {
    let mut fixture = fixture();
    let preview = open(&fixture);
    start_picking(&fixture, &preview, PickModeView::Element);

    pick(&fixture, &preview, element_payload()).expect("picked");

    assert!(fixture.host.calls().contains(&"pick Element".to_owned()));
    assert!(
        fixture
            .host
            .calls()
            .contains(&"snapshot 10.5,20 120.4x31.6".to_owned())
    );
    let Some(PreviewEvent::Picked(picked)) = fixture.preview_events.try_recv().unwrap() else {
        panic!("a pick is published");
    };
    assert_eq!(
        picked.snapshot.as_ref().map(|p| p.display().to_string()),
        Some("/data/snapshots/1.png".to_owned())
    );
    let PreviewPick::Element { element, url } = picked.pick else {
        panic!("an element");
    };
    assert_eq!(url, "http://localhost:5173/settings");
    assert_eq!(element.selector, "main > button.primary");
    assert_eq!(element.element_id, None);
    assert_eq!(element.classes, ["primary", "big"]);
    assert_eq!(element.text, "Save changes");
    assert_eq!(element.source.as_deref(), Some("src/App.tsx:31:7"));
    assert_eq!(element.size(), (120, 32));

    // The pick ended the picking: another one is refused.
    assert!(matches!(
        pick(&fixture, &preview, element_payload()),
        Err(RunError::InvalidPick(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_preview_says_whether_its_page_can_be_captured() {
    let fixture = fixture();
    assert!(open(&fixture).can_capture);

    fixture
        .host
        .without_snapshots
        .store(true, std::sync::atomic::Ordering::SeqCst);

    assert!(!open(&fixture).can_capture);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_snapshots_a_mark_is_published_without_its_image() {
    let mut fixture = fixture();
    fixture
        .host
        .without_snapshots
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let preview = open(&fixture);
    start_picking(&fixture, &preview, PickModeView::Element);

    pick(&fixture, &preview, element_payload()).expect("picked");

    assert!(
        !fixture
            .host
            .calls()
            .iter()
            .any(|call| call.starts_with("snapshot")),
        "no snapshot is asked for: {:?}",
        fixture.host.calls()
    );
    let Some(PreviewEvent::Picked(picked)) = fixture.preview_events.try_recv().unwrap() else {
        panic!("a pick is published");
    };
    assert_eq!(picked.snapshot, None);
    assert!(matches!(picked.pick, PreviewPick::Element { .. }));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_page_cannot_push_picks_by_itself() {
    let mut fixture = fixture();
    let preview = open(&fixture);

    let unasked = pick(&fixture, &preview, element_payload());

    assert!(matches!(unasked, Err(RunError::InvalidPick(_))));
    assert!(fixture.preview_events.try_recv().unwrap().is_none());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn malformed_or_huge_picks_are_refused() {
    let fixture = fixture();
    let preview = open(&fixture);
    start_picking(&fixture, &preview, PickModeView::Element);
    let huge = json!({"kind": "element", "selector": "x".repeat(70_000),
        "rect": {"x": 0, "y": 0, "width": 1, "height": 1}});

    for payload in [
        json!({"kind": "element", "selector": "a"}),
        json!({"kind": "element", "rect": {"x": 0, "y": 0, "width": 1, "height": 1}}),
        json!({"kind": "explode"}),
        json!("element"),
        huge,
    ] {
        assert!(
            matches!(
                pick(&fixture, &preview, payload.clone()),
                Err(RunError::InvalidPick(_))
            ),
            "{payload}"
        );
    }
    assert!(matches!(
        fixture
            .handlers
            .record_preview_pick
            .handle(RecordPreviewPickCommand {
                preview_id: "not-an-id".to_owned(),
                payload: element_payload(),
            }),
        Err(RunError::InvalidId(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_region_is_captured_and_a_cancel_is_published_without_one() {
    let mut fixture = fixture();
    let preview = open(&fixture);
    start_picking(&fixture, &preview, PickModeView::Region);
    pick(
        &fixture,
        &preview,
        json!({"kind": "region", "rect": {"x": 0, "y": 0, "width": 300, "height": 200},
               "url": "http://localhost:5173/"}),
    )
    .expect("picked");
    start_picking(&fixture, &preview, PickModeView::Element);
    pick(&fixture, &preview, json!({"kind": "cancel"})).expect("cancelled");

    let Some(PreviewEvent::Picked(region)) = fixture.preview_events.try_recv().unwrap() else {
        panic!("a region");
    };
    assert!(matches!(region.pick, PreviewPick::Region { .. }));
    assert!(region.snapshot.is_some());
    let Some(PreviewEvent::Picked(cancel)) = fixture.preview_events.try_recv().unwrap() else {
        panic!("a cancel");
    };
    assert_eq!(cancel.pick, PreviewPick::Cancelled);
    assert_eq!(cancel.snapshot, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn picking_stops_on_request() {
    let fixture = fixture();
    let preview = open(&fixture);
    start_picking(&fixture, &preview, PickModeView::Element);

    fixture
        .handlers
        .stop_preview_picking
        .handle(StopPreviewPickingCommand {
            preview_id: preview.id.clone(),
        })
        .expect("stopped");

    assert!(matches!(
        pick(&fixture, &preview, element_payload()),
        Err(RunError::InvalidPick(_))
    ));
    assert!(fixture.host.calls().contains(&"stop picking".to_owned()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_capture_is_saved_and_readable_only_from_the_snapshots() {
    let fixture = fixture();
    let preview = open(&fixture);
    let capture = |area| {
        fixture
            .handlers
            .capture_preview
            .handle(CapturePreviewCommand {
                preview_id: preview.id.clone(),
                area,
            })
    };

    let visible = capture(SnapshotAreaView::Visible).expect("captured");
    let page = capture(SnapshotAreaView::FullPage).expect("captured");
    let empty = capture(SnapshotAreaView::Region {
        rect: rect(0.0, 10.0),
    });

    assert_eq!(visible.path, "/data/snapshots/1.png");
    assert_eq!(page.path, "/data/snapshots/2.png");
    assert!(matches!(empty, Err(RunError::InvalidPick(_))));
    let read = |path: &str| {
        fixture
            .handlers
            .read_preview_snapshot
            .handle(ReadPreviewSnapshotQuery {
                path: path.to_owned(),
            })
    };
    assert_eq!(
        read(&visible.path).ok().as_deref(),
        Some("data:image/png;base64,iVBORw==")
    );
    assert!(matches!(
        read("/etc/passwd"),
        Err(RunError::NotASnapshot(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn previews_close_one_by_one_or_all_at_once() {
    let fixture = fixture();
    let first = open(&fixture);
    open(&fixture);
    open(&fixture);

    fixture
        .handlers
        .close_preview
        .handle(ClosePreviewCommand {
            preview_id: first.id.clone(),
        })
        .expect("closed");
    let closed = fixture
        .handlers
        .close_all_previews
        .handle(CloseAllPreviewsCommand);

    assert_eq!(closed, 2);
    assert!(matches!(
        fixture.handlers.close_preview.handle(ClosePreviewCommand {
            preview_id: first.id
        }),
        Err(RunError::PreviewNotFound(_))
    ));
}
