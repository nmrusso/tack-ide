#![cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "only Windows' pseudo console asks it")
)]

/// The cursor query a terminal's output opens with on Windows, answered by the PTY host itself.
///
/// A Windows pseudo console (ConPTY, as `portable-pty` opens it, inheriting the cursor) first asks
/// the terminal where its cursor is (`ESC[6n`) and runs nothing of its program until it has the
/// answer. A terminal nobody shows (a session or a run before its page attaches, a page that
/// reloads, the tests) would never answer, and its program would never run nor end. So the host
/// answers it, as a new terminal would (`ESC[1;1R`, the top left), and the page never sees it:
/// were the page to answer too, its answer would reach the program as typed input.
///
/// Only the first query, in the first [`Self::LOOKED_AT`] bytes, is the pseudo console's: it comes
/// before anything the program prints, which waits for the answer. Any later one is the program's
/// own and goes to the page, which answers it. A query split between two chunks is found too.
#[derive(Debug, Default)]
pub(crate) struct StartupCursorQuery {
    /// The end of what was looked at so far that may start the query, held back until known.
    pending: Vec<u8>,
    /// How many bytes were looked at.
    looked_at: usize,
    /// The query was found, or will no longer be looked for.
    done: bool,
}

impl StartupCursorQuery {
    /// Where is the cursor (Device Status Report).
    pub(crate) const QUERY: &'static [u8] = b"\x1b[6n";
    /// The cursor is at row 1, column 1: a new terminal's answer.
    pub(crate) const ANSWER: &'static [u8] = b"\x1b[1;1R";
    /// How far into the output the query is looked for.
    pub(crate) const LOOKED_AT: usize = 4096;

    /// Takes `chunk` of the output: what goes on to the page, and whether the query was just
    /// found (then [`Self::ANSWER`] is due). The query itself is left out; bytes that may begin
    /// it at the chunk's end are held back until the next chunk (or [`Self::finish`]).
    pub(crate) fn take(&mut self, chunk: &[u8]) -> (Vec<u8>, bool) {
        if self.done {
            return (chunk.to_vec(), false);
        }
        let mut seen = std::mem::take(&mut self.pending);
        seen.extend_from_slice(chunk);
        self.looked_at += chunk.len();
        if let Some(start) = find(&seen, Self::QUERY) {
            self.done = true;
            seen.drain(start..start + Self::QUERY.len());
            return (seen, true);
        }
        if self.looked_at >= Self::LOOKED_AT {
            self.done = true;
            return (seen, false);
        }
        let kept = partial_query_at_end(&seen);
        self.pending = seen.split_off(seen.len() - kept);
        (seen, false)
    }

    /// The output ended: what was held back goes on.
    pub(crate) fn finish(&mut self) -> Vec<u8> {
        self.done = true;
        std::mem::take(&mut self.pending)
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// How many bytes at the end of `bytes` are the start of the query (fewer than all of it).
fn partial_query_at_end(bytes: &[u8]) -> usize {
    let query = StartupCursorQuery::QUERY;
    (1..query.len())
        .rev()
        .find(|length| bytes.ends_with(&query[..*length]))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_is_answered_once_and_left_out_of_the_output() {
        let mut query = StartupCursorQuery::default();

        let (first, answer) = query.take(b"\x1b[?9001h\x1b[6n\x1b[?1004h");
        let (second, again) = query.take(b"hello \x1b[6n");

        assert_eq!(first, b"\x1b[?9001h\x1b[?1004h");
        assert!(answer);
        assert_eq!(
            second, b"hello \x1b[6n",
            "the program's own query goes to the page"
        );
        assert!(!again);
    }

    #[test]
    fn a_query_split_between_chunks_is_found() {
        let mut query = StartupCursorQuery::default();

        let (first, early) = query.take(b"ab\x1b[");
        let (second, answer) = query.take(b"6ncd");

        assert_eq!(first, b"ab");
        assert!(!early);
        assert_eq!(second, b"cd");
        assert!(answer);
    }

    #[test]
    fn what_only_looked_like_its_start_goes_on() {
        let mut query = StartupCursorQuery::default();

        let (first, _) = query.take(b"ab\x1b");
        let (second, answer) = query.take(b"[0m");

        assert_eq!([first, second].concat(), b"ab\x1b[0m");
        assert!(!answer);
    }

    #[test]
    fn output_without_the_query_goes_on_whole_and_it_is_no_longer_looked_for() {
        let mut query = StartupCursorQuery::default();
        let long = vec![b'x'; StartupCursorQuery::LOOKED_AT];

        let (first, early) = query.take(&long);
        let (second, late) = query.take(b"\x1b[6n");

        assert_eq!(first, long);
        assert!(!early);
        assert_eq!(second, b"\x1b[6n");
        assert!(!late);
    }

    #[test]
    fn what_is_held_back_goes_on_when_the_output_ends() {
        let mut query = StartupCursorQuery::default();

        let (first, _) = query.take(b"bye\x1b[6");

        assert_eq!([first, query.finish()].concat(), b"bye\x1b[6");
    }
}
