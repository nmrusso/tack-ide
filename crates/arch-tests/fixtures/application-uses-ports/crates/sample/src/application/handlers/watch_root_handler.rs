// Offender: a watcher, a socket and a directory walk straight from a handler.
use std::os::unix::net::UnixStream;

use ignore::WalkBuilder;

pub struct WatchRootHandler {
    stream: Option<tokio::net::TcpStream>,
}

impl WatchRootHandler {
    pub fn handle(&self) {
        let _ = notify::recommended_watcher(|_| {});
        let _ = UnixStream::connect("x");
        let _ = WalkBuilder::new(".");
        let _ = &self.stream;
    }
}
