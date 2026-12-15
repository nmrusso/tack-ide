use std::collections::VecDeque;

/// The last bytes a process printed, at most `limit` of them, kept as a ring: adding a chunk
/// costs the chunk (the oldest bytes drop off the front without moving the others), and the
/// kept bytes are put in one piece only when someone reads them.
#[derive(Debug, Clone)]
pub struct OutputTail {
    bytes: VecDeque<u8>,
    limit: usize,
}

impl OutputTail {
    /// Empty; keeps at most `limit` bytes.
    pub fn new(limit: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            limit,
        }
    }

    /// Adds `chunk` after what is kept, dropping the oldest bytes beyond the limit.
    pub fn push(&mut self, chunk: &[u8]) {
        let chunk = &chunk[chunk.len().saturating_sub(self.limit)..];
        let overflow = (self.bytes.len() + chunk.len()).saturating_sub(self.limit);
        self.bytes.drain(..overflow);
        self.bytes.extend(chunk);
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// The kept bytes, oldest first, in one piece.
    pub fn contiguous(&mut self) -> &[u8] {
        self.bytes.make_contiguous()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` chunks of `size` bytes, each filled with its index (mod 251).
    fn chunks(count: usize, size: usize) -> impl Iterator<Item = Vec<u8>> {
        (0..count).map(move |i| vec![u8::try_from(i % 251).unwrap_or_default(); size])
    }

    #[test]
    fn keeps_everything_below_the_limit() {
        let mut tail = OutputTail::new(16);
        assert!(tail.is_empty());

        tail.push(b"one ");
        tail.push(b"two");

        assert!(!tail.is_empty());
        assert_eq!(tail.contiguous(), b"one two");
    }

    #[test]
    fn keeps_only_the_last_bytes_beyond_the_limit() {
        let mut tail = OutputTail::new(8);

        tail.push(b"abcdef");
        tail.push(b"ghij");

        assert_eq!(tail.contiguous(), b"cdefghij");
    }

    #[test]
    fn a_chunk_longer_than_the_limit_keeps_its_end() {
        let mut tail = OutputTail::new(4);
        tail.push(b"ab");

        tail.push(b"0123456789");

        assert_eq!(tail.contiguous(), b"6789");
    }

    #[test]
    fn a_full_tail_takes_a_chunk_without_growing_or_moving_what_it_keeps() {
        const LIMIT: usize = 64 * 1024;
        let mut tail = OutputTail::new(LIMIT);
        for chunk in chunks(LIMIT / 1000 + 1, 1000) {
            tail.push(&chunk);
        }
        let capacity = tail.bytes.capacity();

        let mut wrapped = false;
        for chunk in chunks(500, 1000) {
            tail.push(&chunk);
            assert_eq!(tail.bytes.len(), LIMIT);
            assert_eq!(tail.bytes.capacity(), capacity, "no reallocation per chunk");
            // The ring's start moves instead of the bytes: once it wraps, the kept bytes are
            // in two pieces (a shifting buffer would always have them in one).
            wrapped |= !tail.bytes.as_slices().1.is_empty();
        }

        assert!(
            wrapped,
            "the oldest bytes were shifted out, not dropped off the front"
        );
        assert!(capacity <= 2 * LIMIT, "capacity {capacity}");
        let last = tail.contiguous();
        assert_eq!(last.len(), LIMIT);
        assert_eq!(last[LIMIT - 1], u8::try_from(499 % 251).unwrap_or_default());
    }
}
