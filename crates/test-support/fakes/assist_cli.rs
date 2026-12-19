//! A fake `claude` / `codex` for the Assist adapter tests (never the real CLIs).
//!
//! Records how it was run in `$FAKE_CLI_DIR` (args one per line, cwd, stdin, env, pid), then
//! prints the scenario `$FAKE_CLI_SCENARIO` line by line, where
//! - `@CWD@` / `@BEGIN@` / `@END@` become the working directory (escaped for JSON) / the prompt's
//!   code marker lines,
//! - `#sleep <seconds>` waits,
//! - `#hang` starts a child that sleeps (its pid in `child`) and waits for it.
//!
//! With a `run-git` file in `$FAKE_CLI_DIR`, runs `git status`, `git log` (in one line, and in
//! the format the config says) and `git diff` first, as the real CLIs may do by themselves
//! (their output in `git-status`, `git-log` and `git-diff`). Then prints `$FAKE_CLI_STDERR` on
//! stderr and exits with `$FAKE_CLI_EXIT` (0 by default).

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{self, Command, Output};
use std::thread;
use std::time::Duration;

use crate::{arguments, sleeping_child, variable, working_dir};

pub fn run() -> u8 {
    let dir = variable("FAKE_CLI_DIR");
    let dir = Path::new(&dir);
    let lines: String = arguments()
        .iter()
        .map(|argument| format!("{argument}\n"))
        .collect();
    fs::write(dir.join("args"), lines).expect("args");
    let cwd = working_dir();
    fs::write(dir.join("cwd"), format!("{cwd}\n")).expect("cwd");
    let mut stdin = String::new();
    let _ = io::stdin().read_to_string(&mut stdin);
    fs::write(dir.join("stdin"), &stdin).expect("stdin");
    let environment: String = env::vars()
        .map(|(name, value)| format!("{name}={value}\n"))
        .collect();
    fs::write(dir.join("env"), environment).expect("env");
    fs::write(dir.join("pid"), format!("{}\n", process::id())).expect("pid");
    if dir.join("run-git").is_file() {
        run_git(dir);
    }
    let marker = |prefix: &str| {
        stdin
            .lines()
            .find(|line| line.starts_with(prefix))
            .unwrap_or_default()
            .to_owned()
    };
    let begin = marker("<<<TACK-CODE-BEGIN-");
    let end = marker("<<<TACK-CODE-END-");
    let scenario = variable("FAKE_CLI_SCENARIO");
    if !scenario.is_empty() {
        let text = fs::read_to_string(&scenario).expect("the scenario");
        for line in text.lines() {
            if let Some(seconds) = line.strip_prefix("#sleep ") {
                let seconds: f64 = seconds.trim().parse().expect("seconds");
                thread::sleep(Duration::from_secs_f64(seconds));
            } else if line == "#hang" {
                let mut child = sleeping_child(60);
                fs::write(dir.join("child"), format!("{}\n", child.id())).expect("child");
                let _ = child.wait();
            } else {
                // In a JSON string: a Windows folder's `\` escaped.
                let printed = line
                    .replace("@CWD@", &cwd.replace('\\', "\\\\").replace('"', "\\\""))
                    .replace("@BEGIN@", &begin)
                    .replace("@END@", &end);
                let mut stdout = io::stdout().lock();
                let _ = writeln!(stdout, "{printed}");
                let _ = stdout.flush();
            }
        }
    }
    let stderr = variable("FAKE_CLI_STDERR");
    if !stderr.is_empty() {
        eprintln!("{stderr}");
    }
    variable("FAKE_CLI_EXIT").parse().unwrap_or(0)
}

fn git(args: &[&str]) -> Output {
    Command::new("git").args(args).output().expect("git runs")
}

/// What `git` printed on both streams.
fn printed(output: &Output) -> Vec<u8> {
    let mut both = output.stdout.clone();
    both.extend_from_slice(&output.stderr);
    both
}

fn run_git(dir: &Path) {
    fs::write(
        dir.join("git-status"),
        printed(&git(&["status", "--porcelain"])),
    )
    .expect("status");
    let mut log = Vec::new();
    let subject = git(&["log", "-1", "--format=%s"]);
    log.extend(printed(&subject));
    if subject.status.success() {
        log.extend(printed(&git(&["log", "-1"])));
    }
    fs::write(dir.join("git-log"), log).expect("log");
    let diff = git(&["diff"]);
    let mut text = printed(&diff);
    text.extend(format!("exit {}\n", diff.status.code().unwrap_or(-1)).into_bytes());
    fs::write(dir.join("git-diff"), text).expect("diff");
}
