// Offender: a watcher, a socket, a directory walk and a Win32 open flag straight from a handler.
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
        let _ = windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        let _ = &self.stream;
    }
}
