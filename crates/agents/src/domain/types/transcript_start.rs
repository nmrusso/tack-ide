/// Where to start reading a transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptStart {
    /// From this line (0-based).
    Line(u32),
    /// The last lines: the page ends at the end of the file.
    Tail,
}
