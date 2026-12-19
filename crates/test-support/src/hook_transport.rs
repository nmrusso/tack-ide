//! The app's hook transport for tests: a Unix socket, or on Windows a named pipe. `HookStream` is
//! either end of a connection (a client, as `tack-hook` is, or the end a `FakeHookApp` accepted);
//! its reads are bounded in time on both platforms (a pipe read is not, so on Windows it runs on
//! a thread of its own and is waited for).

use std::io::{self, ErrorKind};
#[cfg(unix)]
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::scratch::{ScratchDir, scratch_dir_in};

/// A scratch directory for a hook listener's socket: under `/tmp` on Unix (a socket path is
/// limited to ~108 bytes); on Windows the usual one (the pipe lives elsewhere).
pub fn hook_socket_dir() -> ScratchDir {
    if cfg!(windows) {
        crate::scratch::scratch_dir()
    } else {
        scratch_dir_in(Path::new("/tmp"))
    }
}

/// Where a test's hook listener listens: `dir/tack-ide/hooks.sock` (a directory the listener
/// creates), or on Windows a pipe of its own, `\\.\pipe\tack-ide-test-<pid>-<n>-<ns>`.
pub fn hook_socket_in(dir: &Path) -> PathBuf {
    if cfg!(windows) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos());
        PathBuf::from(format!(
            r"\\.\pipe\tack-ide-test-{}-{}-{nanos}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    } else {
        dir.join("tack-ide").join("hooks.sock")
    }
}

/// One end of a hook connection.
pub struct HookStream {
    #[cfg(unix)]
    stream: std::os::unix::net::UnixStream,
    #[cfg(windows)]
    pipe: windows::Pipe,
}

impl HookStream {
    /// Connects to the listener at `path`; fails at once when none listens there.
    pub fn connect(path: &Path) -> io::Result<Self> {
        #[cfg(unix)]
        return std::os::unix::net::UnixStream::connect(path).map(|stream| Self { stream });
        #[cfg(windows)]
        return windows::Pipe::connect(path).map(|pipe| Self { pipe });
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(unix)]
        return self.stream.write_all(bytes);
        #[cfg(windows)]
        return self.pipe.write_all(bytes);
    }

    /// Fills `buffer`, waiting at most `wait` for each read; `TimedOut` (or `WouldBlock`) past
    /// it, `UnexpectedEof` when the app closed first.
    pub fn read_exact_within(&mut self, buffer: &mut [u8], wait: Duration) -> io::Result<()> {
        let mut filled = 0;
        while filled < buffer.len() {
            match self.read_within(&mut buffer[filled..], wait)? {
                0 => return Err(ErrorKind::UnexpectedEof.into()),
                read => filled += read,
            }
        }
        Ok(())
    }

    /// Everything until the app closes its end, waiting at most `wait` for each read.
    pub fn read_to_end_within(&mut self, wait: Duration) -> io::Result<Vec<u8>> {
        let mut rest = Vec::new();
        let mut buffer = [0_u8; 4096];
        loop {
            match self.read_within(&mut buffer, wait)? {
                0 => return Ok(rest),
                read => rest.extend_from_slice(&buffer[..read]),
            }
        }
    }

    /// One read, waiting at most `wait`.
    pub fn read_within(&mut self, buffer: &mut [u8], wait: Duration) -> io::Result<usize> {
        #[cfg(unix)]
        {
            // macOS refuses the option (`EINVAL`) once the app closed its end too; then reads
            // never block.
            match self.stream.set_read_timeout(Some(wait)) {
                Err(error)
                    if cfg!(target_vendor = "apple") && error.kind() == ErrorKind::InvalidInput => {
                }
                result => result?,
            }
            self.stream.read(buffer)
        }
        #[cfg(windows)]
        return self.pipe.read_within(buffer, wait);
    }
}

/// A stand-in for the app's hook listener: it listens at a path and accepts connections when
/// asked, nothing more.
pub struct FakeHookApp {
    #[cfg(unix)]
    listener: std::os::unix::net::UnixListener,
    #[cfg(windows)]
    listener: windows::Listener,
}

impl FakeHookApp {
    /// Listens at `path` (a socket file, its folder created, or on Windows a pipe name).
    pub fn bind(path: &Path) -> io::Result<Self> {
        #[cfg(unix)]
        {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::os::unix::net::UnixListener::bind(path).map(|listener| Self { listener })
        }
        #[cfg(windows)]
        return windows::Listener::bind(path).map(|listener| Self { listener });
    }

    /// The next connection, waiting at most `wait`; `None` when none came.
    pub fn accept_within(&self, wait: Duration) -> Option<HookStream> {
        #[cfg(unix)]
        {
            self.listener.set_nonblocking(true).ok()?;
            let (stream, _) = crate::eventually_some(wait, || self.listener.accept().ok())?;
            stream.set_nonblocking(false).ok()?;
            Some(HookStream { stream })
        }
        #[cfg(windows)]
        return self
            .listener
            .accept_within(wait)
            .map(|pipe| HookStream { pipe });
    }
}

#[cfg(windows)]
mod windows {
    use std::io::{self, ErrorKind, Read, Write};
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::thread;
    use std::time::Duration;

    use interprocess::ConnectWaitMode;
    use interprocess::os::windows::named_pipe::{
        DuplexPipeStream, PipeListener, PipeListenerOptions, pipe_mode,
    };

    type Stream = DuplexPipeStream<pipe_mode::Bytes>;

    pub(super) struct Listener {
        listener: Arc<PipeListener<pipe_mode::Bytes, pipe_mode::Bytes>>,
        /// An accept that outlasted its wait: the next one takes its connection.
        outstanding: std::sync::Mutex<Option<Receiver<io::Result<Stream>>>>,
    }

    impl Listener {
        pub(super) fn bind(path: &Path) -> io::Result<Self> {
            PipeListenerOptions::new()
                .path(path)
                .create_duplex::<pipe_mode::Bytes>()
                .map(|listener| Self {
                    listener: Arc::new(listener),
                    outstanding: std::sync::Mutex::default(),
                })
        }

        pub(super) fn accept_within(&self, wait: Duration) -> Option<Pipe> {
            let mut outstanding = self
                .outstanding
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let accepted = outstanding.take().unwrap_or_else(|| {
                let (sender, accepted) = mpsc::sync_channel(1);
                let listener = self.listener.clone();
                thread::spawn(move || {
                    sender.send(listener.accept()).ok();
                });
                accepted
            });
            match accepted.recv_timeout(wait) {
                Ok(stream) => stream.ok().map(Pipe::new),
                Err(_) => {
                    *outstanding = Some(accepted);
                    None
                }
            }
        }
    }

    pub(super) struct Pipe {
        pub(super) stream: Arc<Stream>,
        /// A read that outlasted its wait: the next one takes its result.
        outstanding: Option<Receiver<io::Result<Vec<u8>>>>,
        pending: Vec<u8>,
    }

    impl Pipe {
        pub(super) fn new(stream: Stream) -> Self {
            Self {
                stream: Arc::new(stream),
                outstanding: None,
                pending: Vec::new(),
            }
        }

        pub(super) fn connect(path: &Path) -> io::Result<Self> {
            Stream::connect_by_path_with_wait_mode(
                path,
                ConnectWaitMode::Timeout(Duration::from_secs(5)),
            )
            .map(Self::new)
        }

        /// Writes into the pipe without waiting for the other end to read (no flush: a test that
        /// reads its own reply later would wait for itself).
        pub(super) fn write_all(&self, bytes: &[u8]) -> io::Result<()> {
            let mut stream = &*self.stream;
            stream.write_all(bytes)
        }

        pub(super) fn read_within(
            &mut self,
            buffer: &mut [u8],
            wait: Duration,
        ) -> io::Result<usize> {
            if self.pending.is_empty() {
                let read = self.outstanding.take().unwrap_or_else(|| {
                    let (sender, read) = mpsc::sync_channel(1);
                    let stream = self.stream.clone();
                    let length = buffer.len();
                    thread::spawn(move || {
                        let mut bytes = vec![0_u8; length];
                        let result = (&*stream).read(&mut bytes).map(|read| {
                            bytes.truncate(read);
                            bytes
                        });
                        sender.send(result).ok();
                    });
                    read
                });
                match read.recv_timeout(wait) {
                    Ok(bytes) => self.pending = bytes?,
                    Err(RecvTimeoutError::Timeout) => {
                        self.outstanding = Some(read);
                        return Err(ErrorKind::TimedOut.into());
                    }
                    Err(RecvTimeoutError::Disconnected) => return Err(ErrorKind::BrokenPipe.into()),
                }
            }
            let read = buffer.len().min(self.pending.len());
            buffer[..read].copy_from_slice(&self.pending[..read]);
            self.pending.drain(..read);
            Ok(read)
        }
    }
}
