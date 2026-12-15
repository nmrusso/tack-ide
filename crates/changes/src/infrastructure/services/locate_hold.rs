//! The test's side of a `locate` held by `FakeGit::hold_locate` (feature `test-support`).

use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

/// How long `wait_entered` waits for the held `locate` to start: generous, so a loaded
/// machine does not fail a correct test.
const ENTER_WITHIN: Duration = Duration::from_secs(10);

/// A `locate` held by `FakeGit::hold_locate`.
pub struct LocateHold {
    entered: Receiver<()>,
    release: Sender<()>,
}

impl LocateHold {
    pub(crate) fn new(entered: Receiver<()>, release: Sender<()>) -> Self {
        Self { entered, release }
    }

    /// Waits until the held `locate` started.
    #[expect(clippy::expect_used, reason = "a test fake fails the test loudly")]
    pub fn wait_entered(&self) {
        self.entered
            .recv_timeout(ENTER_WITHIN)
            .expect("the held locate started");
    }

    /// Lets the held `locate` go on.
    pub fn release(&self) {
        self.release.send(()).ok();
    }
}
