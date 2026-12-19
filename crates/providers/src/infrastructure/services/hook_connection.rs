//! One hook's connection to the app, as the listener and the waiting-hook registry use it: a
//! Unix socket, or on Windows a named pipe instance.
//!
//! - [`read_within`](HookConnection::read_within): a read bounded in time (the frame budget).
//! - [`read_until_closed`](HookConnection::read_until_closed): what a waiting hook says before it
//!   goes away (its farewell), blocking until it does or the app let it go.
//! - [`reply`](HookConnection::reply): the one frame the app answers with, then the end.
//! - [`release`](HookConnection::release): the end without a decision (the hook's own prompt
//!   answers).

use std::io;

#[cfg(unix)]
pub(crate) use unix::HookConnection;
#[cfg(windows)]
pub(crate) use windows::HookConnection;

/// One frame: `u32` big-endian length, then `body`.
fn frame(body: &[u8]) -> io::Result<Vec<u8>> {
    let length = u32::try_from(body.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "reply too long"))?;
    let mut frame = Vec::with_capacity(body.len() + 4);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(body);
    Ok(frame)
}

#[cfg(unix)]
mod unix {
    use std::io::{self, Read, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    use super::frame;
    use crate::domain::types::hook_request_id::HookRequestId;
    use crate::infrastructure::services::hook_frame_reader;

    /// How long writing a reply may take (the hook reads it at once).
    const WRITE_BUDGET: Duration = Duration::from_secs(1);

    /// A hook's Unix socket connection.
    pub(crate) struct HookConnection(UnixStream);

    impl HookConnection {
        pub(crate) fn new(stream: UnixStream) -> Self {
            Self(stream)
        }

        pub(crate) fn stream(&self) -> &UnixStream {
            &self.0
        }

        pub(crate) fn try_clone(&self) -> io::Result<Self> {
            self.0.try_clone().map(Self)
        }

        /// Reads what arrives within `left`; `TimedOut` (or `WouldBlock`) when nothing does.
        pub(crate) fn read_within(
            &mut self,
            buffer: &mut [u8],
            left: Duration,
        ) -> io::Result<usize> {
            hook_frame_reader::set_read_timeout(&self.0, Some(left))?;
            self.0.read(buffer)
        }

        /// Blocks until the hook closes its end (or the connection fails or is let go), keeping
        /// the first `max` bytes it said; whatever else it sends is ignored.
        pub(crate) fn read_until_closed(&self, max: u64) -> (Vec<u8>, io::Result<()>) {
            let mut said = Vec::new();
            if let Err(error) = hook_frame_reader::set_read_timeout(&self.0, None) {
                return (said, Err(error));
            }
            let mut reader = &self.0;
            let read = Read::by_ref(&mut reader)
                .take(max)
                .read_to_end(&mut said)
                .and_then(|_| io::copy(&mut reader, &mut io::sink()))
                .map(drop);
            (said, read)
        }

        /// Writes one frame and closes the connection.
        pub(crate) fn reply(mut self, body: &[u8]) -> io::Result<()> {
            let frame = frame(body)?;
            self.0.set_write_timeout(Some(WRITE_BUDGET))?;
            let written = self.0.write_all(&frame).and_then(|()| self.0.flush());
            self.0.shutdown(Shutdown::Both).ok();
            written
        }

        /// Ends the connection without a reply: the hook reads its end.
        pub(crate) fn release(self, _request: &HookRequestId) {
            self.0.shutdown(Shutdown::Both).ok();
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::io::{self, Read, Write};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::thread;
    use std::time::Duration;

    use interprocess::os::windows::named_pipe::{DuplexPipeStream, pipe_mode};

    use super::frame;
    use crate::domain::types::hook_request_id::HookRequestId;
    use crate::infrastructure::mappers::hook_reply_mapper;

    type Pipe = DuplexPipeStream<pipe_mode::Bytes>;

    /// How much one read of a waiting hook's pipe takes.
    const CHUNK: usize = 64 * 1024;

    /// A hook's named pipe connection.
    ///
    /// A synchronous read of a pipe cannot be bounded in time nor cut from another thread without
    /// `unsafe` (`CancelIoEx`, `DisconnectNamedPipe`), so a read bounded in time
    /// (`read_within`) runs on a thread of its own and is waited for; one that outlasts its wait
    /// is picked up by the next read. A hook that sends its frame has no read left pending, so
    /// the app's end closes when the connection is dropped, as on Unix. A waiting hook's is read
    /// until it closes (`read_until_closed`), so its pipe stays open after the reply until the
    /// hook, which reads the reply at once and exits, closes its own end; `release` therefore
    /// sends the reply without a decision, which `tack-hook` takes as a closed connection.
    /// Writes go to the pipe directly: it is overlapped, so a write does not wait behind a
    /// pending read.
    #[derive(Clone)]
    pub(crate) struct HookConnection {
        pipe: Arc<Pipe>,
        reads: Arc<Mutex<Reads>>,
    }

    /// The reads under way and what they brought that was not taken yet.
    #[derive(Default)]
    struct Reads {
        /// A read that outlasted its wait: the next one takes its result.
        outstanding: Option<Receiver<io::Result<Vec<u8>>>>,
        pending: Vec<u8>,
    }

    impl HookConnection {
        pub(crate) fn new(pipe: Pipe) -> Self {
            Self {
                pipe: Arc::new(pipe),
                reads: Arc::default(),
            }
        }

        /// The pid of the process at the other end, as the system tells it.
        pub(crate) fn client_process_id(&self) -> io::Result<u32> {
            self.pipe.client_process_id()
        }

        #[expect(clippy::unnecessary_wraps, reason = "the same signature as on Unix")]
        pub(crate) fn try_clone(&self) -> io::Result<Self> {
            Ok(self.clone())
        }

        /// Reads what arrives within `left`; `TimedOut` when nothing does, `Ok(0)` once the hook
        /// closed its end.
        #[expect(
            clippy::needless_pass_by_ref_mut,
            reason = "the same signature as on Unix, where a socket read needs it"
        )]
        pub(crate) fn read_within(
            &mut self,
            buffer: &mut [u8],
            left: Duration,
        ) -> io::Result<usize> {
            let mut reads = self.reads();
            if reads.pending.is_empty() {
                let read = reads
                    .outstanding
                    .take()
                    .unwrap_or_else(|| read_on_a_thread(self.pipe.clone(), buffer.len()));
                match read.recv_timeout(left) {
                    Ok(bytes) => reads.pending = bytes?,
                    Err(RecvTimeoutError::Timeout) => {
                        reads.outstanding = Some(read);
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "nothing arrived in time",
                        ));
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        return Err(io::Error::other("the pipe's reading thread ended"));
                    }
                }
            }
            Ok(reads.take(buffer))
        }

        /// Blocks until the hook closes its end (or the connection fails), keeping the first
        /// `max` bytes it said; whatever else it sends is ignored.
        pub(crate) fn read_until_closed(&self, max: u64) -> (Vec<u8>, io::Result<()>) {
            let max = usize::try_from(max).unwrap_or(usize::MAX);
            let mut said = Vec::new();
            let mut keep = |bytes: &[u8]| {
                let room = max.saturating_sub(said.len()).min(bytes.len());
                said.extend_from_slice(&bytes[..room]);
            };
            let mut reads = self.reads();
            keep(&std::mem::take(&mut reads.pending));
            if let Some(read) = reads.outstanding.take() {
                match read.recv() {
                    Ok(Ok(bytes)) if bytes.is_empty() => return (said, Ok(())),
                    Ok(Ok(bytes)) => keep(&bytes),
                    Ok(Err(error)) => return (said, Err(error)),
                    Err(_) => {
                        return (
                            said,
                            Err(io::Error::other("the pipe's reading thread ended")),
                        );
                    }
                }
            }
            let mut buffer = vec![0_u8; CHUNK];
            let mut pipe = &*self.pipe;
            loop {
                match pipe.read(&mut buffer) {
                    Ok(0) => return (said, Ok(())),
                    Ok(read) => keep(&buffer[..read]),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => return (said, Err(error)),
                }
            }
        }

        /// Writes one frame into the pipe (which holds a whole reply: no wait for the hook to
        /// read it, unlike a flush); the connection ends once the hook, which reads it at once,
        /// closes.
        pub(crate) fn reply(self, body: &[u8]) -> io::Result<()> {
            let frame = frame(body)?;
            let mut pipe = &*self.pipe;
            pipe.write_all(&frame)
        }

        /// Ends the hook's wait without a decision: the reply without one (see the type).
        pub(crate) fn release(self, request: &HookRequestId) {
            let body = hook_reply_mapper::to_body(request, None);
            if let Err(error) = self.reply(&body) {
                tracing::debug!(%request, %error, "a waiting hook cannot be released");
            }
        }

        fn reads(&self) -> std::sync::MutexGuard<'_, Reads> {
            self.reads.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl Reads {
        /// Moves what is pending into `buffer`, as much as fits.
        fn take(&mut self, buffer: &mut [u8]) -> usize {
            let read = buffer.len().min(self.pending.len());
            buffer[..read].copy_from_slice(&self.pending[..read]);
            self.pending.drain(..read);
            read
        }
    }

    /// One read of up to `length` bytes of `pipe`, on a thread of its own; its result arrives on
    /// the receiver (an empty one at the end of the pipe).
    fn read_on_a_thread(pipe: Arc<Pipe>, length: usize) -> Receiver<io::Result<Vec<u8>>> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let spawned = thread::Builder::new()
            .name("hook-pipe-read".to_owned())
            .spawn({
                let sender = sender.clone();
                move || {
                    let mut bytes = vec![0_u8; length];
                    let read = loop {
                        match (&*pipe).read(&mut bytes) {
                            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                            other => break other,
                        }
                    };
                    sender
                        .send(read.map(|read| {
                            bytes.truncate(read);
                            bytes
                        }))
                        .ok();
                }
            });
        if let Err(error) = spawned {
            sender.send(Err(error)).ok();
        }
        receiver
    }
}
