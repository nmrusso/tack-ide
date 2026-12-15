//! Helpers both end-to-end suites share.

use std::os::unix::net::{UnixListener, UnixStream};

use test_support::{TIMEOUT, eventually_some};

/// The hook's connection, waited for up to `TIMEOUT`: a hook that gives up never connects, and
/// a plain `accept` would then hold the test forever.
pub fn accept_hook(listener: &UnixListener) -> UnixStream {
    listener
        .set_nonblocking(true)
        .expect("nonblocking listener");
    let (stream, _) =
        eventually_some(TIMEOUT, || listener.accept().ok()).expect("the hook never connected");
    stream.set_nonblocking(false).expect("blocking stream");
    stream
}
