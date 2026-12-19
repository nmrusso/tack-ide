//! The fake program of the crates' tests (never a real CLI): one program that plays the role it
//! is installed with (`test_support::fake_program`), on every platform. Std only: `build.rs`
//! builds it with `rustc` alone.
//!
//! Roles:
//! - `claude-version`, `codex-version`: print the version line of `claude` / `codex`.
//! - `fails`: prints `boom` on stderr, exits 3. `silent`: exits 0, prints nothing.
//! - `prints-path`: prints `path=<its PATH>`.
//! - `hangs`: starts a child that sleeps 30 s (its pid in `sleep.pid` beside the program) and
//!   waits for it.
//! - `sleeps`: sleeps 30 s, whatever its arguments.
//! - `reads-line`: reads a line of its stdin, then exits.
//! - `recording-git`: appends `GIT_OPTIONAL_LOCKS=<value or unset>` to `../git-calls.log` (from
//!   the folder it runs in), then runs the real `git` with its arguments.
//! - `user-config-git`: runs the real `git` with `../user.gitconfig` as the user's own config.
//! - `gh`: the Pulls module's fake `gh` ([`gh`]). `gh-pr-42`: every branch has the open pull
//!   request #42.
//! - `assist-cli`: the Assist module's fake `claude` / `codex` ([`assist_cli`]).
//! - `claude-session`: prints `cwd=`, `args=` and `tack=` (its `TACK_SESSION_ID`), exits 7.
//! - `claude-interactive`: prints a banner with its `TACK_SESSION_ID`, then runs until killed.
//! - `claude-args`: prints `args=…`, then runs until killed.
//! - `claude-reading-input`: on Unix puts its terminal in raw mode without echo (`stty`),
//!   prints `ready`, then every byte it reads, visibly (`cat -v`).
//! - `flooding-claude`: prints `flood starts`, the numbers 1 to 2 000 000, `flood ends`, then
//!   runs until killed.
//! - `codex-session`: Codex's session file when started without arguments, then `pid=… args=…`,
//!   then runs until killed ([`codex_session`]).
//! - `lsp`: a stdio language server ([`lsp`]).
//! - `steps`: runs the steps its arguments name, as a short shell script would ([`steps`]).
//! - `sleep`: sleeps `TACK_FAKE_SECONDS` (300 by default): what the others start as a child.
//! - `records-args`: writes its arguments, one per line, to `args.txt` beside the name it was
//!   started as (the stand-in app of the relaunch tests).
//!
//! Its role: `TACK_FAKE_ROLE` (set for the children it starts itself), else `<program>.role`
//! beside it (Windows), else the name of the folder its real file is in (Unix:
//! `roles/<role>/tack-fake`).

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a fake program of the tests fails loudly on what its test set up wrong"
)]

mod assist_cli;
mod codex_session;
mod gh;
mod json;
mod lsp;
mod steps;

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::thread;
use std::time::Duration;

fn main() -> ExitCode {
    let role = role();
    let code = match role.as_str() {
        "claude-version" => print_line("2.1.346 (Claude Code)"),
        "codex-version" => print_line("codex-cli 0.169.0"),
        "fails" => {
            eprintln!("boom");
            3
        }
        "silent" => 0,
        "prints-path" => print_line(&format!("path={}", variable("PATH"))),
        "hangs" => hangs(),
        "sleeps" => {
            thread::sleep(Duration::from_secs(30));
            0
        }
        "reads-line" => {
            let mut line = String::new();
            let _ = io::stdin().lock().read_line(&mut line);
            0
        }
        "recording-git" => recording_git(),
        "user-config-git" => user_config_git(),
        "gh" => gh::run(),
        "gh-pr-42" => gh::pull_request_42(),
        "assist-cli" => assist_cli::run(),
        "claude-session" => claude_session(),
        "claude-interactive" => {
            print_line(&format!(
                "claude (fake) tack={}",
                variable("TACK_SESSION_ID")
            ));
            sleep_until_killed()
        }
        "claude-args" => {
            print_line(&format!("args={}", arguments().join(" ")));
            sleep_until_killed()
        }
        "claude-reading-input" => claude_reading_input(),
        "flooding-claude" => flooding_claude(),
        "codex-session" => codex_session::run(),
        "lsp" => lsp::run(),
        "steps" => steps::run(),
        "records-args" => {
            let lines: String = arguments().iter().map(|arg| format!("{arg}\n")).collect();
            fs::write(home().join("args.txt"), lines).expect("arguments recorded");
            0
        }
        "sleep" => {
            let seconds = env::var("TACK_FAKE_SECONDS")
                .ok()
                .and_then(|seconds| seconds.parse().ok())
                .unwrap_or(300);
            thread::sleep(Duration::from_secs(seconds));
            0
        }
        other => panic!("tack-fake: no role `{other}`"),
    };
    ExitCode::from(code)
}

fn role() -> String {
    if let Ok(role) = env::var("TACK_FAKE_ROLE") {
        return role;
    }
    let program = env::current_exe().expect("the program's path");
    if let Ok(role) = fs::read_to_string(program.with_extension("role")) {
        return role.trim().to_owned();
    }
    let real = program.canonicalize().unwrap_or(program);
    real.parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .expect("a role folder")
        .to_owned()
}

/// Its arguments, without its name.
pub fn arguments() -> Vec<String> {
    env::args().skip(1).collect()
}

/// A variable of its environment, empty when unset (as the shell's `$NAME`).
pub fn variable(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

/// The folder of the name it was started as (`dirname "$0"`), else of its program.
pub fn home() -> PathBuf {
    let started_as = env::args_os().next().map(PathBuf::from).unwrap_or_default();
    match started_as.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => env::current_exe()
            .expect("the program's path")
            .parent()
            .expect("its folder")
            .to_path_buf(),
    }
}

/// The folder it runs in, as `pwd` prints it.
pub fn working_dir() -> String {
    env::current_dir()
        .expect("its working directory")
        .display()
        .to_string()
}

/// Prints `line` and a newline at once (as `echo` does).
pub fn print_line(line: &str) -> u8 {
    let mut stdout = io::stdout().lock();
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
    0
}

/// Starts this program again as a child that sleeps `seconds`, its output inherited.
pub fn sleeping_child(seconds: u64) -> Child {
    Command::new(env::current_exe().expect("the program's path"))
        .env("TACK_FAKE_ROLE", "sleep")
        .env("TACK_FAKE_SECONDS", seconds.to_string())
        .spawn()
        .expect("the sleeping child starts")
}

/// Appends `text` to `file`.
pub fn append(file: &Path, text: &str) {
    let mut opened = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap_or_else(|error| panic!("cannot append to {}: {error}", file.display()));
    opened.write_all(text.as_bytes()).expect("appended");
}

fn sleep_until_killed() -> u8 {
    thread::sleep(Duration::from_secs(300));
    0
}

fn hangs() -> u8 {
    let mut child = sleeping_child(30);
    fs::write(home().join("sleep.pid"), format!("{}\n", child.id())).expect("pid written");
    let _ = child.wait();
    0
}

/// The real `git` with its arguments; its exit code.
fn real_git(command: &mut Command) -> u8 {
    let status = command
        .args(arguments())
        .status()
        .expect("the real git starts");
    status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(1)
}

fn recording_git() -> u8 {
    let locks = env::var("GIT_OPTIONAL_LOCKS").unwrap_or_else(|_| "unset".to_owned());
    let log = Path::new(&working_dir()).join("../git-calls.log");
    append(&log, &format!("GIT_OPTIONAL_LOCKS={locks}\n"));
    real_git(&mut Command::new("git"))
}

fn user_config_git() -> u8 {
    let config = Path::new(&working_dir()).join("../user.gitconfig");
    real_git(
        Command::new("git")
            .env("GIT_CONFIG_GLOBAL", config)
            .env("GIT_CONFIG_NOSYSTEM", "1"),
    )
}

fn claude_session() -> u8 {
    print_line(&format!("cwd={}", working_dir()));
    print_line(&format!("args={}", arguments().join(" ")));
    print_line(&format!("tack={}", variable("TACK_SESSION_ID")));
    7
}

fn claude_reading_input() -> u8 {
    if cfg!(unix) {
        let _ = Command::new("stty").args(["raw", "-echo"]).status();
    }
    print_line("ready");
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut buffer = [0_u8; 1024];
    while let Ok(read) = stdin.read(&mut buffer) {
        if read == 0 {
            break;
        }
        let visible: String = buffer[..read].iter().map(|byte| visibly(*byte)).collect();
        let _ = stdout.write_all(visible.as_bytes());
        let _ = stdout.flush();
    }
    0
}

/// A byte as `cat -v` shows it: a control character as `^X` (ESC as `^[`, CR as `^M`), DEL as
/// `^?`, a byte past ASCII as `M-` and its ASCII form; a newline and a tab as they are.
fn visibly(byte: u8) -> String {
    match byte {
        b'\n' | b'\t' => char::from(byte).to_string(),
        0..=31 => format!("^{}", char::from(byte + 64)),
        127 => "^?".to_owned(),
        128..=255 => format!("M-{}", visibly(byte - 128)),
        _ => char::from(byte).to_string(),
    }
}

fn flooding_claude() -> u8 {
    print_line("flood starts");
    {
        let mut stdout = io::BufWriter::new(io::stdout().lock());
        for number in 1..=2_000_000 {
            let _ = writeln!(stdout, "{number}");
        }
        let _ = stdout.flush();
    }
    print_line("flood ends");
    sleep_until_killed()
}
