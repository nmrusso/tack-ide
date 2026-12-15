use std::fmt;

use crate::domain::types::review_error::ReviewError;

/// The lines a comment is on: 1-based, `start` to `end` inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LineRange {
    start: u32,
    end: u32,
}

impl LineRange {
    pub fn new(start: u32, end: u32) -> Result<Self, ReviewError> {
        if start == 0 || end < start {
            return Err(ReviewError::InvalidLines { start, end });
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> u32 {
        self.start
    }

    pub fn end(self) -> u32 {
        self.end
    }

    /// How many lines it spans.
    pub fn len(self) -> u32 {
        self.end - self.start + 1
    }

    /// The same number of lines from `start`.
    pub fn moved_to(self, start: u32) -> Self {
        Self {
            start,
            end: start + (self.end - self.start),
        }
    }
}

/// `12` for one line, `12-14` for several.
impl fmt::Display for LineRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(formatter, "{}", self.start)
        } else {
            write!(formatter, "{}-{}", self.start, self.end)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_one_based_and_run_forward() {
        assert_eq!(
            LineRange::new(0, 1),
            Err(ReviewError::InvalidLines { start: 0, end: 1 })
        );
        assert_eq!(
            LineRange::new(5, 4),
            Err(ReviewError::InvalidLines { start: 5, end: 4 })
        );
        let range = LineRange::new(3, 5).expect("valid");
        assert_eq!((range.start(), range.end(), range.len()), (3, 5, 3));
    }

    #[test]
    fn reads_as_a_line_or_a_span_and_moves_whole() {
        assert_eq!(LineRange::new(7, 7).expect("valid").to_string(), "7");
        let range = LineRange::new(3, 5).expect("valid");
        assert_eq!(range.to_string(), "3-5");
        assert_eq!(range.moved_to(10).to_string(), "10-12");
    }
}
