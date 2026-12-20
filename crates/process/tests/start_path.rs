//! The path a program is started with: `\\?\` left out where Win32 reads the plain form the same
//! way (a text rule, tested on every platform).

use std::path::{Path, PathBuf};

use process::start_path;

fn started(path: &str) -> PathBuf {
    start_path(Path::new(path))
}

#[test]
fn a_canonical_drive_path_loses_its_verbatim_prefix() {
    assert_eq!(
        started(r"\\?\C:\Users\me\AppData\Local\Temp\tack-x1"),
        Path::new(r"C:\Users\me\AppData\Local\Temp\tack-x1")
    );
    assert_eq!(started(r"\\?\d:\"), Path::new(r"d:\"));
    assert_eq!(started(r"\\?\C:\work\app\"), Path::new(r"C:\work\app\"));
    assert_eq!(
        started(r"\\?\C:\Proyectos\café\npm\claude.cmd"),
        Path::new(r"C:\Proyectos\café\npm\claude.cmd")
    );
}

#[test]
fn a_path_without_the_prefix_is_kept() {
    for path in [r"C:\work", "/home/me/work", r"\\server\share\work", "work"] {
        assert_eq!(started(path), Path::new(path), "{path}");
    }
}

#[test]
fn a_path_whose_plain_form_reads_otherwise_keeps_its_prefix() {
    let long = format!(r"\\?\C:\{}", "a".repeat(257));
    for path in [
        r"\\?\UNC\server\share\work",
        r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\work",
        r"\\?\C:",
        r"\\?\C:\work\.\app",
        r"\\?\C:\work\..\app",
        r"\\?\C:\work.",
        r"\\?\C:\work \app",
        r"\\?\C:\work\\app",
        r"\\?\C:\work\NUL",
        r"\\?\C:\work\com1.txt",
        r"\\?\C:\work\aux .log",
        r"\\?\C:\wo<rk",
        r"\\?\C:\work\a/b",
        "\\\\?\\C:\\work\u{1}",
        long.as_str(),
    ] {
        assert_eq!(started(path), Path::new(path), "{path}");
    }
}

#[test]
fn the_longest_plain_path_still_loses_its_prefix() {
    let plain = format!(r"C:\{}", "a".repeat(256));
    assert_eq!(started(&format!(r"\\?\{plain}")), Path::new(&plain));
}
