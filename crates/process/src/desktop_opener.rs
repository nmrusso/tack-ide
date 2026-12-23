//! A link or a folder opened in the desktop's program for it.

use std::ffi::OsStr;
use std::io;
use std::process::{Command, Stdio};
use std::thread;

use crate::app_image::leave_app_image_out;

/// What asks the desktop, in order: the next one only when the one before is not installed.
const OPENERS: [&[&str]; 2] = [&["xdg-open"], &["gio", "open"]];

/// Opens `target` (a URL or a path) in the desktop's program for it, without waiting for that
/// program, which gets none of the AppImage's environment ([`leave_app_image_out`]): a browser
/// started here would load the AppImage's libraries.
///
/// # Errors
///
/// The opener cannot be started (`NotFound`: none is installed).
pub fn open_with_desktop(target: impl AsRef<OsStr>) -> io::Result<()> {
    let mut missing = io::Error::from(io::ErrorKind::NotFound);
    for opener in OPENERS {
        let [program, args @ ..] = opener else {
            continue;
        };
        let mut command = Command::new(program);
        command
            .args(args)
            .arg(target.as_ref())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        leave_app_image_out(&mut command);
        match command.spawn() {
            Ok(mut child) => {
                // Reaped when it ends, without making the caller wait for it.
                thread::spawn(move || child.wait());
                return Ok(());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = error,
            Err(error) => return Err(error),
        }
    }
    Err(missing)
}
