//! Which arguments a Windows batch file (`.cmd`, `.bat`: npm's `claude.cmd`, `codex.cmd`) may
//! be started with in a PTY.
//!
//! Windows starts a batch file through `cmd.exe`, which reads its command line again with its
//! own rules (`&`, `|`, `%VAR%`…), and the shim hands its arguments on with `%*`: an argument
//! holding one of them would run something else (the "BatBadBut" class). `std::process::Command`
//! escapes arguments for `cmd.exe`, but a PTY program is started by `portable-pty`, which quotes
//! them for C programs only. So a batch file is started only when every argument holds nothing
//! `cmd.exe` reads ([`is_plain`]); otherwise it is refused, never started with a risk.

/// Whether `program` is a batch file, which Windows runs through `cmd.exe`.
pub(crate) fn is_batch_file(program: &str) -> bool {
    std::path::Path::new(program)
        .extension()
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
        })
}

/// Whether `argument` reaches a batch file as it is: letters, digits, spaces (the argument is
/// then quoted, and `cmd.exe` keeps a quoted part whole) and `-_.,:;=/\+@#$*?~'[]{}`, or any
/// character beyond ASCII that is not a control one. Never a quote, `%`, `!`, `^`, `&`, `|`,
/// `<`, `>`, `(`, `)`, a backquote nor a control character; never empty.
pub(crate) fn is_plain(argument: &str) -> bool {
    const PLAIN: &str = r" -_.,:;=/\+@#$*?~'[]{}";
    !argument.is_empty()
        && argument.chars().all(|character| {
            if character.is_ascii() {
                character.is_ascii_alphanumeric() || PLAIN.contains(character)
            } else {
                !character.is_control()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_and_bat_files_are_batch_files_whatever_their_case() {
        assert!(is_batch_file(
            r"C:\Users\someone\AppData\Roaming\npm\claude.cmd"
        ));
        assert!(is_batch_file(r"C:\tools\RUN.BAT"));
        assert!(!is_batch_file(r"C:\Users\someone\.local\bin\claude.exe"));
        assert!(!is_batch_file("/usr/bin/claude"));
    }

    #[test]
    fn what_a_session_passes_is_plain() {
        for argument in [
            "--session-id",
            "01890a5d-ac96-774b-bcce-b302099a8057",
            "--name",
            "Fix the login page",
            "résumé",
            r"C:\Users\someone\project",
            "--model=opus",
        ] {
            assert!(is_plain(argument), "{argument}");
        }
    }

    #[test]
    fn what_cmd_reads_is_not_plain() {
        for argument in [
            "a & calc",
            "a | b",
            "a > out",
            "<in",
            "%PATH%",
            "!x!",
            "^",
            "(x)",
            r#"{"a":1}"#,
            "a\nb",
            "a\tb",
            "`x`",
            "",
        ] {
            assert!(!is_plain(argument), "{argument:?}");
        }
    }
}
