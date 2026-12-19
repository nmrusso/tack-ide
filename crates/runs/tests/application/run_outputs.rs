use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use runs::{AttachRunOutputCommand, ListRunsQuery, RunOutput, StartRunCommand};
use shared::OutputFlow;

use crate::fakes::{Fixture, WORKTREE, fixture, t};

/// How much recent output a run keeps (TECHNICAL: the last 512 KiB are replayed).
const RECENT: usize = 512 * 1024;

/// Every chunk a view was sent, in order.
#[derive(Default)]
struct Sent(Mutex<Vec<Vec<u8>>>);

impl RunOutput for Sent {
    fn send(&self, chunk: Vec<u8>) {
        self.0.lock().expect("sent chunks").push(chunk);
    }
}

/// Line `i` of a chatty process, 1 KiB long.
fn line(i: usize) -> String {
    format!("{i:06} {}\n", "x".repeat(1024 - 8))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_view_attaching_after_more_than_the_limit_gets_the_tail_in_one_piece() {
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
    let mut printed = String::new();
    for i in 0..700 {
        let line = line(i);
        fixture.terminals.print(&t(1), &line);
        printed.push_str(&line);
    }
    let view = Arc::new(Sent::default());

    fixture
        .handlers
        .attach_run_output
        .handle(AttachRunOutputCommand { run_id: run.id }, view.clone())
        .expect("attached");
    fixture.terminals.print(&t(1), "live\n");

    let sent = view.0.lock().expect("sent chunks").clone();
    assert_eq!(
        sent.len(),
        2,
        "the recent output in one chunk, then the live one"
    );
    assert_eq!(sent[0].len(), RECENT);
    assert_eq!(sent[0], printed.as_bytes()[printed.len() - RECENT..]);
    assert_eq!(sent[1], b"live\n");
}

/// A view of the page that stops reading once its flow is full.
struct View {
    flow: OutputFlow,
    got: Mutex<Vec<String>>,
}

impl View {
    /// One that has room for nothing else, or for everything.
    fn new(full: bool) -> Arc<Self> {
        let flow = OutputFlow::new(0);
        assert!(!full || flow.admit(1024 * 1024));
        Arc::new(Self {
            flow,
            got: Mutex::default(),
        })
    }

    fn got(&self) -> String {
        self.got.lock().expect("lock").concat()
    }
}

impl RunOutput for View {
    fn send(&self, chunk: Vec<u8>) {
        if self.flow.admit(chunk.len()) {
            let chunk = String::from_utf8(chunk).expect("text");
            self.got.lock().expect("lock").push(chunk);
        }
    }

    fn process_ended(&self) {
        self.flow.finish();
    }

    fn release(&self) {
        self.flow.close();
    }
}

/// Only reached when a wait never ends.
const DEADLINE: Duration = Duration::from_secs(10);

/// A started run of `fixture` streaming to `view`; its id.
fn streaming(fixture: &Fixture, view: &Arc<View>) -> String {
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
    attach(fixture, &run.id, view);
    run.id
}

fn attach(fixture: &Fixture, run_id: &str, view: &Arc<View>) {
    fixture
        .handlers
        .attach_run_output
        .handle(
            AttachRunOutputCommand {
                run_id: run_id.to_owned(),
            },
            view.clone(),
        )
        .expect("attached");
}

/// The run prints `text` from its reader's thread; answers once it went on.
fn print(fixture: &Fixture, text: &str) -> mpsc::Receiver<()> {
    let output = fixture.terminals.outputs.lock().expect("lock")[&t(1)].clone();
    let chunk = text.as_bytes().to_vec();
    let (done, went_on) = mpsc::channel();
    thread::spawn(move || {
        output.send(chunk);
        done.send(()).ok();
    });
    went_on
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_viewed_again_lets_go_of_the_view_it_waited_for_and_loses_nothing() {
    let fixture = fixture();
    let stalled = View::new(true);
    let run = streaming(&fixture, &stalled);
    let waiting = print(&fixture, "Local: http://localhost:5173/\n");
    assert!(waiting.recv_timeout(Duration::from_millis(50)).is_err());
    let url = |fixture: &Fixture| {
        fixture.handlers.list_runs.handle(ListRunsQuery {})[0]
            .url
            .clone()
    };
    assert_eq!(
        url(&fixture).as_deref(),
        Some("http://localhost:5173/"),
        "its page is known although its output waits"
    );

    let again = View::new(false);
    attach(&fixture, &run, &again);

    waiting.recv_timeout(DEADLINE).expect("the wait ended");
    print(&fixture, "ready\n")
        .recv_timeout(DEADLINE)
        .expect("sent");
    assert_eq!(again.got(), "Local: http://localhost:5173/\nready\n");
    assert!(stalled.got().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_that_ends_while_its_output_waits_leaves_all_of_it() {
    let fixture = fixture();
    let view = View::new(true);
    streaming(&fixture, &view);
    let waiting = print(&fixture, "last words\n");
    assert!(waiting.recv_timeout(Duration::from_millis(50)).is_err());

    let output = fixture.terminals.outputs.lock().expect("lock")[&t(1)].clone();
    output.process_ended();

    waiting.recv_timeout(DEADLINE).expect("the wait ended");
    assert_eq!(view.got(), "last words\n");
}
