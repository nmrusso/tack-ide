//! Reads the one frame a hook connection carries (the wire protocol `tack-hook` speaks):
//!
//! ```text
//! u32 big-endian length N (1 ..= MAX_FRAME_BYTES) | N bytes: the JSON envelope
//! ```
//!
//! The whole frame must arrive within `budget`, so a client that stalls cannot hold the
//! listener.

use std::io::{self, ErrorKind};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

#[cfg(unix)]
use nix::errno::Errno;

use crate::infrastructure::services::hook_connection::HookConnection;

/// Largest envelope accepted (`tack-hook` drops a tool's output to stay under it).
pub(crate) const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn read(connection: &mut HookConnection, budget: Duration) -> io::Result<Vec<u8>> {
    let deadline = Instant::now() + budget;
    let mut length = [0_u8; 4];
    read_exact_until(connection, &mut length, deadline)?;
    let length = usize::try_from(u32::from_be_bytes(length)).unwrap_or(usize::MAX);
    if length == 0 || length > MAX_FRAME_BYTES {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("frame length {length} outside 1..={}", MAX_FRAME_BYTES),
        ));
    }
    let mut body = vec![0_u8; length];
    read_exact_until(connection, &mut body, deadline)?;
    Ok(body)
}

fn read_exact_until(
    connection: &mut HookConnection,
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
        match connection.read_within(&mut buffer[filled..], left) {
            Ok(0) => return Err(io::Error::from(ErrorKind::UnexpectedEof)),
            Ok(read) => filled += read,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Bounds how long a read of `stream` may block (`None`: no bound).
///
/// macOS refuses any socket option (`EINVAL`) once both directions of the connection are shut
/// down, as when the hook wrote its frame and closed before it is read; a read then never
/// blocks (what is buffered, then the end), so there is nothing to bound.
#[cfg(unix)]
pub(crate) fn set_read_timeout(stream: &UnixStream, timeout: Option<Duration>) -> io::Result<()> {
    match stream.set_read_timeout(timeout) {
        Err(error)
            if cfg!(target_vendor = "apple")
                && error.raw_os_error().map(Errno::from_raw) == Some(Errno::EINVAL) =>
        {
            Ok(())
        }
        result => result,
    }
}
