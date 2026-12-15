use crate::domain::model::line_hunk::LineHunk;

/// The hunks of a `git diff -U0` of one file, from its `@@ -a[,b] +c[,d] @@` headers (a count
/// left out is 1). Lines that are not hunk headers are skipped.
pub(crate) fn zero_context_hunks(diff: &[u8]) -> Vec<LineHunk> {
    String::from_utf8_lossy(diff)
        .lines()
        .filter_map(|line| line.strip_prefix("@@ -"))
        .filter_map(|header| {
            let mut ranges = header.split(' ');
            let (_, old_count) = range(ranges.next()?)?;
            let (new_start, new_count) = range(ranges.next()?.strip_prefix('+')?)?;
            LineHunk::from_ranges(old_count, new_start, new_count)
        })
        .collect()
}

/// `start[,count]` → (start, count).
fn range(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}
