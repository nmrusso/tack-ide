//! Bytes a program printed (git's output) as an OS string.

use std::ffi::OsString;

/// `bytes` as an OS string: as they are on Unix, where an OS string is bytes; read as UTF-8 on
/// Windows, where git prints UTF-8 (anything else is replaced).
#[cfg(unix)]
pub(crate) fn os_string(bytes: &[u8]) -> OsString {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::OsStr::from_bytes(bytes).to_owned()
}

/// `bytes` as an OS string: as they are on Unix, where an OS string is bytes; read as UTF-8 on
/// Windows, where git prints UTF-8 (anything else is replaced).
#[cfg(not(unix))]
pub(crate) fn os_string(bytes: &[u8]) -> OsString {
    OsString::from(String::from_utf8_lossy(bytes).into_owned())
}
