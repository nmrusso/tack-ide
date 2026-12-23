//! What the system's program for a file would run instead of showing: a script, a program, a
//! shortcut to one, told by what the file starts with, since the system may look at that and not
//! at the name.

/// How much of a file is looked at, in bytes.
pub(crate) const HEAD: u64 = 4096;

/// What the file starts with says it is a program, a script or a launcher, whatever its name.
pub(crate) fn starts_like_a_program(head: &[u8]) -> bool {
    const PROGRAMS: [&[u8]; 9] = [
        b"#!",
        b"\x7fELF",
        b"MZ",
        // Mach-O, in both byte orders and sizes, and universal.
        b"\xfe\xed\xfa\xce",
        b"\xfe\xed\xfa\xcf",
        b"\xce\xfa\xed\xfe",
        b"\xcf\xfa\xed\xfe",
        b"\xca\xfe\xba\xbe",
        b"\xbe\xba\xfe\xca",
    ];
    const LAUNCHER: &[u8] = b"[Desktop Entry]";
    let text = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head);
    PROGRAMS.iter().any(|program| text.starts_with(program))
        || text
            .split(|byte| *byte == b'\n')
            .any(|line| line.trim_ascii() == LAUNCHER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_under_another_name_is_known_by_its_start() {
        for head in [
            b"#!/bin/sh\n".as_slice(),
            b"\x7fELF\x02",
            b"MZ\x90",
            b"\xcf\xfa\xed\xfe",
            b"\xef\xbb\xbf#!/bin/sh",
            b"# a comment\n[Desktop Entry]\r\nExec=x",
        ] {
            assert!(starts_like_a_program(head), "{head:?}");
        }
        for head in [b"\x89PNG".as_slice(), b"%PDF-1.7", b"# Title", b""] {
            assert!(!starts_like_a_program(head), "{head:?}");
        }
    }
}
