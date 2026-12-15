use std::io::{self, Read};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// A pipe read to its end on a thread of its own (`drain_in_background`).
pub(crate) struct OutputDrain {
    /// What was read: once, when the pipe closed or at the marker.
    pub(crate) output: Receiver<io::Result<Vec<u8>>>,
    /// Disconnected once the pipe closed (nothing is ever sent).
    closed: Receiver<()>,
}

impl OutputDrain {
    /// Whether the pipe closes within `wait` (no one holds it open any more).
    pub(crate) fn closes_within(&self, wait: Duration) -> bool {
        matches!(
            self.closed.recv_timeout(wait),
            Err(RecvTimeoutError::Disconnected)
        )
    }
}

/// Reads `pipe` to its end on its own thread (the child never blocks on a full pipe) and sends
/// what it read. No pipe (discarded): an empty output, at once, and closed.
///
/// With `complete_at`, what was read is sent as soon as it holds that marker, cut right after
/// it; the rest is still read, and thrown away, until the pipe closes.
pub(crate) fn drain_in_background(
    pipe: Option<impl Read + Send + 'static>,
    complete_at: Option<Vec<u8>>,
) -> io::Result<OutputDrain> {
    let (sender, output) = mpsc::channel();
    let (open, closed) = mpsc::channel::<()>();
    let drain = OutputDrain { output, closed };
    let Some(mut pipe) = pipe else {
        let _ = sender.send(Ok(Vec::new()));
        return Ok(drain);
    };
    thread::Builder::new()
        .name("process-output".to_owned())
        .spawn(move || {
            let read = read_until(&mut pipe, complete_at.as_deref());
            let complete = read.as_ref().is_ok_and(|(_, at_marker)| *at_marker);
            let _ = sender.send(read.map(|(bytes, _)| bytes));
            if complete {
                // Whoever still holds the pipe never blocks on it.
                let _ = io::copy(&mut pipe, &mut io::sink());
            }
            drop(open);
        })?;
    Ok(drain)
}

/// What `pipe` gives until it closes, or until it holds `marker` (then cut right after it,
/// with `true`).
fn read_until(pipe: &mut impl Read, marker: Option<&[u8]>) -> io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 8 * 1024];
    loop {
        let read = match pipe.read(&mut chunk) {
            Ok(0) => return Ok((bytes, false)),
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let searched_from = bytes.len();
        bytes.extend_from_slice(&chunk[..read]);
        if let Some(end) = marker.and_then(|marker| marker_end(&bytes, marker, searched_from)) {
            bytes.truncate(end);
            return Ok((bytes, true));
        }
    }
}

/// Where the first `marker` ends in `bytes`, looking only where it could include bytes from
/// `new_from` on (it may straddle two reads).
fn marker_end(bytes: &[u8], marker: &[u8], new_from: usize) -> Option<usize> {
    if marker.is_empty() {
        return Some(0);
    }
    let start = new_from.saturating_sub(marker.len() - 1);
    bytes[start..]
        .windows(marker.len())
        .position(|window| window == marker)
        .map(|position| start + position + marker.len())
}
