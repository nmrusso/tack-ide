//! A path a program is started with, without the `\\?\` of a canonical Windows path when the
//! plain form names the same file.
//!
//! `cmd.exe` (which runs npm's `claude.cmd`) cannot use a `\\?\C:\…` folder: it says "UNC paths
//! are not supported", falls back to the Windows folder, and the batch file's own folder
//! (`%~dp0`) then names nothing. Windows PowerShell 5.1's file commands refuse such paths too.

use std::path::{Path, PathBuf};

const VERBATIM: &str = r"\\?\";
/// The longest path the plain form may name (`MAX_PATH`, its final NUL left out).
const MAX_PLAIN_LEN: usize = 259;
/// What a Win32 path component cannot hold (control characters aside).
const NOT_IN_A_NAME: &str = r#"<>:"/|?*"#;
/// Device names Win32 reads as devices, whatever the extension.
const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// `path` without a leading `\\?\` when what follows is a drive path (`C:\…`) that Win32
/// reads the same way: shorter than `MAX_PATH`, no `.` or `..` component, no component ending
/// in a dot or a space, holding a character a name cannot hold or naming a device (`NUL`,
/// `COM1`…). Otherwise, or without the prefix, `path` as it is. On every platform (a plain
/// text rule), applied on Windows only.
pub fn start_path(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    match text.strip_prefix(VERBATIM) {
        Some(plain) if reads_the_same_plain(plain) => PathBuf::from(plain),
        _ => path.to_path_buf(),
    }
}

fn reads_the_same_plain(plain: &str) -> bool {
    let bytes = plain.as_bytes();
    let drive =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\';
    if !drive || plain.encode_utf16().count() > MAX_PLAIN_LEN {
        return false;
    }
    // A folder may end with one `\`.
    let after_drive = &plain[3..];
    let names = after_drive.strip_suffix('\\').unwrap_or(after_drive);
    names.is_empty() || names.split('\\').all(is_plain_name)
}

fn is_plain_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.ends_with(['.', ' '])
        && !name
            .chars()
            .any(|character| character.is_control() || NOT_IN_A_NAME.contains(character))
        && !DEVICES
            .iter()
            .any(|device| stem.eq_ignore_ascii_case(device))
}
