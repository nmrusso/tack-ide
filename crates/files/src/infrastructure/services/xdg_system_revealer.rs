use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use process::{leave_app_image_out, open_with_desktop};

use crate::application::ports::system_revealer::SystemRevealer;
use crate::domain::types::files_error::FilesError;

/// `SystemRevealer` for Linux desktops: asks the file manager to select the entry over D-Bus
/// (`org.freedesktop.FileManager1.ShowItems`, through `dbus-send`) and falls back to opening its
/// folder with `xdg-open` ([`open_with_desktop`]). Neither waits for the file manager.
#[derive(Debug, Default)]
pub(crate) struct XdgSystemRevealer;

impl XdgSystemRevealer {
    /// `file://` URI of an absolute path, percent-encoding everything but unreserved characters
    /// and `/`.
    fn file_uri(path: &Path) -> String {
        let mut uri = String::from("file://");
        for byte in path.as_os_str().as_encoded_bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                    uri.push(char::from(*byte));
                }
                other => {
                    // Writing to a `String` cannot fail.
                    let _ = write!(uri, "%{other:02X}");
                }
            }
        }
        uri
    }

    fn show_items(path: &Path) -> bool {
        let mut ask = Command::new("dbus-send");
        ask.args([
            "--session",
            "--print-reply",
            "--dest=org.freedesktop.FileManager1",
            "--type=method_call",
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1.ShowItems",
        ])
        .arg(format!("array:string:{}", Self::file_uri(path)))
        .arg("string:")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        leave_app_image_out(&mut ask);
        ask.status().is_ok_and(|status| status.success())
    }
}

impl SystemRevealer for XdgSystemRevealer {
    fn reveal(&self, path: &Path) -> Result<(), FilesError> {
        if Self::show_items(path) {
            return Ok(());
        }
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        open_with_desktop(folder).map_err(|error| FilesError::Reveal {
            path: path.display().to_string(),
            reason: error.to_string(),
        })
    }
}
