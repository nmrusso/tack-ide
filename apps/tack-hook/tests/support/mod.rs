//! Helpers both end-to-end suites share: where the fake app listens, and the frames on its end.

use serde_json::Value;
use std::path::{Path, PathBuf};
use test_support::{FakeHookApp, HookStream, ScratchDir, TIMEOUT, hook_socket_dir, hook_socket_in};

/// A scratch directory for the socket (a short path on Unix; a pipe of its own on Windows).
pub fn scratch() -> ScratchDir {
    hook_socket_dir()
}

/// Where the fake app (or the app) listens in `dir`; nothing listens there until it binds.
pub fn socket_in(dir: &ScratchDir) -> PathBuf {
    hook_socket_in(dir.path())
}

/// A fake app listening at `socket`.
pub fn fake_app(socket: &Path) -> FakeHookApp {
    FakeHookApp::bind(socket).expect("fake app")
}

/// The hook's connection, waited for up to `TIMEOUT`: a hook that gives up never connects.
pub fn accept_hook(app: &FakeHookApp) -> HookStream {
    app.accept_within(TIMEOUT)
        .expect("the hook never connected")
}

/// One frame (u32 BE length + body) from `stream`, as JSON.
pub fn read_frame(stream: &mut HookStream) -> Value {
    let mut length = [0_u8; 4];
    stream
        .read_exact_within(&mut length, TIMEOUT)
        .expect("length");
    let mut body = vec![0_u8; u32::from_be_bytes(length) as usize];
    stream.read_exact_within(&mut body, TIMEOUT).expect("body");
    serde_json::from_slice(&body).expect("JSON frame")
}
