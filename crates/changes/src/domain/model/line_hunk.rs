use crate::domain::types::line_change_kind::LineChangeKind;

/// A run of lines of a file on disk that differs from `HEAD`: lines `start_line..=end_line`
/// (1-based) of the file as it is now. A deletion is a single line: the one the removed lines
/// followed (1 when they were at the top).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineHunk {
    kind: LineChangeKind,
    start_line: u32,
    end_line: u32,
}

impl LineHunk {
    /// The hunk of a zero-context diff (`@@ -old_start,old_count +new_start,new_count @@`):
    /// nothing old is added, nothing new is a deletion, both is modified. `None` when it changes
    /// nothing.
    pub fn from_ranges(old_count: u32, new_start: u32, new_count: u32) -> Option<Self> {
        let kind = match (old_count, new_count) {
            (0, 0) => return None,
            (0, _) => LineChangeKind::Added,
            (_, 0) => LineChangeKind::Deleted,
            _ => LineChangeKind::Modified,
        };
        if kind == LineChangeKind::Deleted {
            let line = new_start.max(1);
            return Some(Self::new(kind, line, line));
        }
        let start = new_start.max(1);
        Some(Self::new(kind, start, start.saturating_add(new_count - 1)))
    }

    /// A whole new file of `lines` lines, all added; `None` when it is empty.
    pub fn whole_file(lines: u32) -> Option<Self> {
        (lines > 0).then(|| Self::new(LineChangeKind::Added, 1, lines))
    }

    fn new(kind: LineChangeKind, start_line: u32, end_line: u32) -> Self {
        Self {
            kind,
            start_line,
            end_line,
        }
    }

    pub fn kind(&self) -> LineChangeKind {
        self.kind
    }

    pub fn start_line(&self) -> u32 {
        self.start_line
    }

    pub fn end_line(&self) -> u32 {
        self.end_line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hunk(kind: LineChangeKind, start: u32, end: u32) -> LineHunk {
        LineHunk::new(kind, start, end)
    }

    #[test]
    fn new_lines_without_old_ones_are_added() {
        assert_eq!(
            LineHunk::from_ranges(0, 3, 2),
            Some(hunk(LineChangeKind::Added, 3, 4))
        );
    }

    #[test]
    fn old_lines_replaced_by_new_ones_are_modified() {
        assert_eq!(
            LineHunk::from_ranges(1, 7, 3),
            Some(hunk(LineChangeKind::Modified, 7, 9))
        );
    }

    #[test]
    fn old_lines_without_new_ones_are_a_deletion_after_a_line() {
        assert_eq!(
            LineHunk::from_ranges(2, 5, 0),
            Some(hunk(LineChangeKind::Deleted, 5, 5))
        );
        assert_eq!(
            LineHunk::from_ranges(2, 0, 0),
            Some(hunk(LineChangeKind::Deleted, 1, 1))
        );
    }

    #[test]
    fn nothing_changed_is_no_hunk() {
        assert_eq!(LineHunk::from_ranges(0, 4, 0), None);
    }

    #[test]
    fn a_whole_new_file_is_added_unless_empty() {
        assert_eq!(
            LineHunk::whole_file(3),
            Some(hunk(LineChangeKind::Added, 1, 3))
        );
        assert_eq!(LineHunk::whole_file(0), None);
    }
}
