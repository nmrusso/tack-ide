use crate::domain::types::terminal_error::TerminalError;

/// Columns × rows of a terminal grid. Both go from 1 to `MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    cols: u16,
    rows: u16,
}

impl TerminalSize {
    /// Largest accepted value for columns and rows.
    pub const MAX: u16 = 1000;

    /// A grid of `cols` × `rows`, each from 1 to `MAX`.
    ///
    /// # Errors
    ///
    /// `InvalidSize` when columns or rows are outside `1..=MAX`.
    pub fn new(cols: u16, rows: u16) -> Result<Self, TerminalError> {
        let in_range = |value: u16| (1..=Self::MAX).contains(&value);
        if in_range(cols) && in_range(rows) {
            Ok(Self { cols, rows })
        } else {
            Err(TerminalError::InvalidSize {
                cols,
                rows,
                max: Self::MAX,
            })
        }
    }

    pub fn cols(self) -> u16 {
        self.cols
    }

    pub fn rows(self) -> u16 {
        self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sizes_within_range() {
        let size = TerminalSize::new(80, 24).expect("valid size");
        assert_eq!((size.cols(), size.rows()), (80, 24));
        assert!(TerminalSize::new(1, 1).is_ok());
        assert!(TerminalSize::new(TerminalSize::MAX, TerminalSize::MAX).is_ok());
    }

    #[test]
    fn rejects_zero_columns_or_rows() {
        assert_eq!(
            TerminalSize::new(0, 24),
            Err(TerminalError::InvalidSize {
                cols: 0,
                rows: 24,
                max: TerminalSize::MAX
            })
        );
        assert!(TerminalSize::new(80, 0).is_err());
    }

    #[test]
    fn rejects_sizes_above_the_maximum() {
        assert!(TerminalSize::new(TerminalSize::MAX + 1, 24).is_err());
        assert!(TerminalSize::new(80, TerminalSize::MAX + 1).is_err());
    }
}
