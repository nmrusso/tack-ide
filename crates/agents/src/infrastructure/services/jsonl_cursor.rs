use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use crate::infrastructure::services::transcript_file;

/// How much one `JsonlCursor::advance` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadLimit {
    /// Every complete line.
    All,
    /// This many lines.
    Lines(u32),
    /// This many lines, or fewer once they hold `JsonlCursor::MAX_PAGE_BYTES` (one at least).
    Page(u32),
}

/// A position in a JSONL file that only grows: the byte `offset` and the 0-based `line` of the
/// next complete line. A last line without its `\n` is still being written and is left for
/// later. Only a regular file is read (`transcript_file`), never past the size it had when opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct JsonlCursor {
    offset: u64,
    line: u32,
}

impl JsonlCursor {
    /// Bytes kept of one line (images come inline, as base64). A longer line is given cut, and
    /// its rest is skipped.
    pub(crate) const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;
    /// Bytes of lines in one page, but for its last line.
    pub(crate) const MAX_PAGE_BYTES: usize = 32 * 1024 * 1024;
    /// A larger file is not read: finding a line means reading the ones before it.
    pub(crate) const MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;

    /// At the start of line `line` (or at the end, if the file has fewer complete lines). A
    /// missing file is empty.
    pub(crate) fn at_line(path: &Path, line: u32) -> io::Result<Self> {
        let mut cursor = Self::default();
        cursor.advance(path, ReadLimit::Lines(line), |_, _| {})?;
        Ok(cursor)
    }

    /// After the last complete line.
    pub(crate) fn at_end(path: &Path) -> io::Result<Self> {
        let mut cursor = Self::default();
        cursor.advance(path, ReadLimit::All, |_, _| {})?;
        Ok(cursor)
    }

    /// The 0-based number of the next line to read.
    pub(crate) fn line(&self) -> u32 {
        self.line
    }

    /// Reads the complete lines from here up to `limit`, passing each with its number to `each`,
    /// and moves past them. A file that shrank (rewritten) is read
    /// again from its start.
    pub(crate) fn advance(
        &mut self,
        path: &Path,
        limit: ReadLimit,
        mut each: impl FnMut(u32, &str),
    ) -> io::Result<()> {
        let (mut file, size) = match transcript_file::open(path, Self::MAX_FILE_BYTES) {
            Ok(opened) => opened,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        if size < self.offset {
            *self = Self::default();
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut reader = BufReader::new(file.take(size - self.offset));
        let mut line = Vec::new();
        let mut lines = 0;
        let mut kept_bytes = 0;
        while limit.allows_another(lines, kept_bytes) {
            let Some(bytes) = read_line(&mut reader, &mut line, Self::MAX_LINE_BYTES)? else {
                break;
            };
            let text = String::from_utf8_lossy(&line);
            each(self.line, text.trim_end_matches('\r'));
            self.offset += bytes;
            self.line = self.line.saturating_add(1);
            lines += 1;
            kept_bytes += line.len();
        }
        Ok(())
    }
}

impl ReadLimit {
    /// Whether one more line may be read after `lines` lines of `bytes` bytes.
    fn allows_another(self, lines: u32, bytes: usize) -> bool {
        match self {
            Self::All => true,
            Self::Lines(max) => lines < max,
            Self::Page(max) => lines < max && bytes < JsonlCursor::MAX_PAGE_BYTES,
        }
    }
}

/// Reads the next line into `line` without its `\n`, its first `max` bytes at most; how many bytes
/// it takes in the file, or `None` when it has no `\n` yet.
fn read_line(reader: &mut impl BufRead, line: &mut Vec<u8>, max: usize) -> io::Result<Option<u64>> {
    line.clear();
    let mut bytes = 0;
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(None);
        }
        let end = available.iter().position(|byte| *byte == b'\n');
        let content = &available[..end.unwrap_or(available.len())];
        let room = max - line.len();
        line.extend_from_slice(&content[..content.len().min(room)]);
        let read = content.len() + usize::from(end.is_some());
        reader.consume(read);
        bytes += read as u64;
        if end.is_some() {
            return Ok(Some(bytes));
        }
    }
}
