//! How much of a repository's workflow the app reads, keeps and answers (TECHNICAL.md §3.5
//! Workflows). A repository writes its own profile and files, and they are read without anyone
//! asking (the sessions list draws a badge per session), so every quantity has an end. A large but
//! ordinary repository (hundreds of plans of hundreds of tasks, several worktrees) stays well
//! below each of them.

/// Artifacts a profile may declare.
pub const MAX_ARTIFACTS: usize = 64;
/// Characters of an artifact's `path` or `glob`, as written.
pub const MAX_PATTERN_CHARS: usize = 1_024;
/// Characters of an artifact's id, and of its label (both repeated in answers).
pub const MAX_NAME_CHARS: usize = 200;

/// Bytes of one file that is read.
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
/// Tasks kept of one file; the rest are only counted.
pub const MAX_TASKS_PER_FILE: usize = 2_000;
/// Characters kept of one task's text, its mark included.
pub const MAX_TASK_TEXT_CHARS: usize = 2_000;
/// Characters of the current task in a progress summary, its mark included.
pub const MAX_CURRENT_TASK_CHARS: usize = 200;

/// Files looked at below one artifact's folder.
pub const MAX_WALK_FILES: usize = 20_000;
/// Folders below an artifact's folder a `**` crosses.
pub const MAX_WALK_DEPTH: usize = 12;

/// Folder entries looked at for one answer, every artifact and working tree together.
pub const MAX_ENTRIES: usize = 200_000;
/// Files in one answer.
pub const MAX_FILES: usize = 20_000;
/// Bytes of the paths in one answer.
pub const MAX_PATH_BYTES: usize = 4 * 1024 * 1024;
/// Bytes read for one answer (at most one file more: a read is not cut halfway).
pub const MAX_READ_BYTES: u64 = 128 * 1024 * 1024;
/// Tasks in one answer.
pub const MAX_TASKS: usize = 100_000;
/// Bytes of the tasks' texts in one answer.
pub const MAX_TASK_TEXT_BYTES: usize = 16 * 1024 * 1024;
