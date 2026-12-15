//! The LSP base protocol over a byte stream: a header block (`Content-Length: <bytes>`, other
//! headers ignored, each line ended by `\r\n`) and an empty line, then the JSON body.

use std::io::{self, BufRead, ErrorKind, Read};

/// Bodies larger than this are treated as a broken stream (a server never sends them).
const MAX_BODY: usize = 64 * 1024 * 1024;
const MAX_HEADER_LINE: u64 = 8 * 1024;

/// One framed message ready to write.
pub(crate) fn encode(body: &str) -> Vec<u8> {
    let mut frame = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    frame.extend_from_slice(body.as_bytes());
    frame
}

/// The next message body, or `None` at end of stream. A malformed frame is an
/// `InvalidData` error (the stream cannot be resynchronised).
pub(crate) fn read_message(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let Some(length) = read_headers(reader)? else {
        return Ok(None);
    };
    let mut body = vec![0_u8; length];
    reader.read_exact(&mut body)?;
    String::from_utf8(body)
        .map(Some)
        .map_err(|_| invalid("the message body is not UTF-8"))
}

/// The `Content-Length` of the next header block; `None` at a clean end of stream.
fn read_headers(reader: &mut impl BufRead) -> io::Result<Option<usize>> {
    let mut length = None;
    let mut started = false;
    loop {
        let mut line = Vec::new();
        let read = reader
            .by_ref()
            .take(MAX_HEADER_LINE)
            .read_until(b'\n', &mut line)?;
        if read == 0 {
            return if started {
                Err(io::Error::new(
                    ErrorKind::UnexpectedEof,
                    "the stream ended inside a header",
                ))
            } else {
                Ok(None)
            };
        }
        if !line.ends_with(b"\n") {
            return Err(invalid("header line too long"));
        }
        let text = String::from_utf8_lossy(&line);
        let text = text.trim_end_matches(['\r', '\n']);
        if text.is_empty() {
            if !started {
                // Stray blank line between messages.
                continue;
            }
            return length
                .map(Some)
                .ok_or_else(|| invalid("a header block without Content-Length"));
        }
        started = true;
        if let Some((name, value)) = text.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            let parsed = value
                .trim()
                .parse::<usize>()
                .map_err(|_| invalid("a Content-Length that is not a number"))?;
            if parsed > MAX_BODY {
                return Err(invalid("a message larger than the limit"));
            }
            length = Some(parsed);
        }
    }
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, reason.to_owned())
}
