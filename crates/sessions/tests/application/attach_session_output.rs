//! A reloaded page takes a session's output up again, also when the CLI was waiting for the page
//! before.

use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use sessions::{
    AttachSessionOutputCommand, ReleaseSessionOutputsCommand, SessionError, SessionId,
    SessionOutput,
};
use shared::OutputFlow;

use crate::fakes::{Fixture, create_command, fixture, terminal};

/// Only reached when a wait never ends.
const DEADLINE: Duration = Duration::from_secs(10);

/// A page's channel: what it got, read only when the test says so.
struct PageOutput {
    flow: OutputFlow,
    got: Mutex<Vec<String>>,
}

impl PageOutput {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            flow: OutputFlow::new(0),
            got: Mutex::default(),
        })
    }

    fn got(&self) -> Vec<String> {
        self.got.lock().expect("lock").clone()
    }
}

impl SessionOutput for PageOutput {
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

/// A session of `fixture` whose output goes to `page`; its id.
fn started(fixture: &Fixture, page: &Arc<PageOutput>) -> String {
    fixture
        .handlers
        .create_session
        .handle(
            create_command(fixture.project, providers::ProviderKindView::Claude, None),
            page.clone(),
        )
        .expect("created")
        .id
}

fn attach(fixture: &Fixture, session_id: &str, page: &Arc<PageOutput>) -> Result<(), SessionError> {
    fixture.handlers.attach_session_output.handle(
        AttachSessionOutputCommand {
            session_id: session_id.to_owned(),
        },
        page.clone(),
    )
}

/// Prints `chunk` from a thread of its own (the terminal's reader); answers once it went on.
fn print(fixture: &Fixture, chunk: &str) -> mpsc::Receiver<()> {
    let output = fixture.terminals.output_of(&terminal(1));
    let chunk = chunk.as_bytes().to_vec();
    let (done, went_on) = mpsc::channel();
    thread::spawn(move || {
        output.send(chunk);
        done.send(()).ok();
    });
    went_on
}

#[test]
fn a_reloaded_page_gets_the_chunk_that_waited_for_the_one_before_and_what_follows() {
    let fixture = fixture();
    let before = PageOutput::new();
    let session = started(&fixture, &before);
    print(&fixture, "one ")
        .recv_timeout(DEADLINE)
        .expect("sent");
    assert!(before.flow.admit(1024 * 1024), "the page stops reading");
    let waiting = print(&fixture, "two ");
    assert!(waiting.recv_timeout(Duration::from_millis(50)).is_err());

    fixture
        .handlers
        .release_session_outputs
        .handle(ReleaseSessionOutputsCommand);
    waiting.recv_timeout(DEADLINE).expect("the wait ended");
    print(&fixture, "three ")
        .recv_timeout(DEADLINE)
        .expect("no page, no wait");
    let after = PageOutput::new();
    attach(&fixture, &session, &after).expect("attached");
    print(&fixture, "four")
        .recv_timeout(DEADLINE)
        .expect("sent");

    assert_eq!(after.got(), ["one two three ", "four"]);
    assert_eq!(before.got(), ["one "]);
}

#[test]
fn attaching_again_without_a_reload_releases_the_channel_before() {
    let fixture = fixture();
    let before = PageOutput::new();
    let session = started(&fixture, &before);
    assert!(before.flow.admit(1024 * 1024), "the page stops reading");
    let waiting = print(&fixture, "words");
    assert!(waiting.recv_timeout(Duration::from_millis(50)).is_err());

    let after = PageOutput::new();
    attach(&fixture, &session, &after).expect("attached");

    waiting.recv_timeout(DEADLINE).expect("the wait ended");
    assert_eq!(after.got(), ["words"]);
    assert!(before.got().is_empty());
}

#[test]
fn a_cli_that_ended_before_the_page_attached_waits_for_nobody() {
    let fixture = fixture();
    let session = started(&fixture, &PageOutput::new());
    print(&fixture, &"x".repeat(200 * 1024))
        .recv_timeout(DEADLINE)
        .expect("sent");
    fixture.terminals.output_of(&terminal(1)).process_ended();

    let page = PageOutput::new();
    attach(&fixture, &session, &page).expect("attached");

    print(&fixture, "last words")
        .recv_timeout(DEADLINE)
        .expect("the last output does not wait");
    assert_eq!(page.got().last().map(String::as_str), Some("last words"));
}

#[test]
fn a_session_whose_terminal_ended_has_nothing_to_stream_and_an_unknown_one_is_an_error() {
    let fixture = fixture();
    let session = started(&fixture, &PageOutput::new());
    fixture.terminals.end(&terminal(1));
    let page = PageOutput::new();

    attach(&fixture, &session, &page).expect("nothing to stream is not an error");
    let unknown = attach(&fixture, &SessionId::new().to_string(), &page);

    assert!(page.got().is_empty());
    assert!(matches!(unknown, Err(SessionError::SessionNotFound(_))));
}
