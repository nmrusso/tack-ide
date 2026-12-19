//! The path value objects every module validates its inputs with, under one normalization rule
//! (the system's paths: `/`-separated, and on Windows with a drive, `\`- or `/`-separated):
//!
//! - **control characters** (`char::is_control`: C0, DEL, C1, so NUL and newlines) are refused;
//! - **`.` components, repeated and trailing `/`** are dropped (`a/./b/` is `a/b`);
//! - **`..` components** are refused, never collapsed (`a/../b` is refused, not `b`);
//! - surrounding whitespace is kept: trimming a form field is the caller's choice.
//!
//! A `RelativePath` never leaves its root (it also refuses a Windows-style root, `\x` or `C:`);
//! an `AbsolutePath` is the one key of a folder (a worktree) or a file, so every spelling of a
//! worktree keys the same in every module. A `PathAlias` relates a folder's given spelling to its
//! real one (links followed), so what a watcher reports compares with what the app holds.
//! `path_comparison` compares two paths as the system does (no case on Windows).

pub(crate) mod absolute_path;
pub(crate) mod path_alias;
pub(crate) mod path_comparison;
pub(crate) mod path_error;
pub(crate) mod relative_path;

/// The first rule every path passes: no control characters.
fn refuse_control_characters(text: &str) -> Result<(), path_error::PathError> {
    if text.chars().any(char::is_control) {
        Err(path_error::PathError::ControlCharacter)
    } else {
        Ok(())
    }
}
