//! Reads the one frame a hook connection carries (the wire protocol `tack-hook` speaks):
//!
//! ```text
//! u32 big-endian length N (1 ..= MAX_FRAME_BYTES) | N bytes: the JSON envelope
//! ```
//!
//! The whole frame must arrive within `budget`, so a client that stalls cannot hold the
//! listener.

use std::io::{self, ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// Largest envelope accepted (`tack-hook` drops a tool's output to stay under it).
pub(crate) const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn read(stream: &mut UnixStream, budget: Duration) -> io::Result<Vec<u8>> {
    let deadline = Instant::now() + budget;
    let mut length = [0_u8; 4];
    read_exact_until(stream, &mut length, deadline)?;
    let length = usize::try_from(u32::from_be_bytes(length)).unwrap_or(usize::MAX);
    if length == 0 || length > MAX_FRAME_BYTES {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("frame length {length} outside 1..={}", MAX_FRAME_BYTES),
        ));
    }
    let mut body = vec![0_u8; length];
    read_exact_until(stream, &mut body, deadline)?;
    Ok(body)
}

fn read_exact_until(
    stream: &mut UnixStream,
    buffer: &mut [u8],
    deadline: Instant,
) -> io::Result<()> {
    let mut filled = 0;
    while filled < buffer.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(
                ErrorKind::TimedOut,
                "frame not received in time",
            ));
        }
        stream.set_read_timeout(Some(left))?;
        match stream.read(&mut buffer[filled..]) {
            Ok(0) => return Err(io::Error::from(ErrorKind::UnexpectedEof)),
            Ok(read) => filled += read,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
