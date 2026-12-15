use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use sessions::{ReleaseSessionOutputsCommand, SessionOutput};

use crate::fakes::{create_command, fixture, terminal};

#[derive(Default)]
struct CountingOutput {
    released: AtomicUsize,
}

impl SessionOutput for CountingOutput {
    fn send(&self, _chunk: Vec<u8>) {}

    fn release(&self) {
        self.released.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_reloaded_ui_releases_every_output_channel_once() {
    let fixture = fixture();
    let first = Arc::new(CountingOutput::default());
    let second = Arc::new(CountingOutput::default());
    for output in [&first, &second] {
        fixture
            .handlers
            .create_session
            .handle(
                create_command(fixture.project, providers::ProviderKindView::Claude, None),
                output.clone(),
            )
            .expect("created");
    }

    let released = fixture
        .handlers
        .release_session_outputs
        .handle(ReleaseSessionOutputsCommand);
    let again = fixture
        .handlers
        .release_session_outputs
        .handle(ReleaseSessionOutputsCommand);

    assert_eq!(released, 2);
    assert_eq!(again, 0, "released once");
    assert_eq!(first.released.load(Ordering::SeqCst), 1);
    assert_eq!(second.released.load(Ordering::SeqCst), 1);
}

#[test]
fn the_output_of_a_terminal_that_ended_is_not_kept() {
    let fixture = fixture();
    let output = Arc::new(CountingOutput::default());
    fixture
        .handlers
        .create_session
        .handle(
            create_command(fixture.project, providers::ProviderKindView::Claude, None),
            output,
        )
        .expect("created");
    fixture.terminals.end(&terminal(1));

    assert_eq!(
        fixture
            .handlers
            .release_session_outputs
            .handle(ReleaseSessionOutputsCommand),
        0
    );
}
