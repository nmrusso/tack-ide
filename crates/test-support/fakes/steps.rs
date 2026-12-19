//! The `steps` role: runs the steps its arguments name, in order, as a short shell script would.
//!
//! - `print:<text>` / `line:<text>`: `text` on stdout, without / with a newline; `err:<text>`:
//!   `text` and a newline on stderr. Each write goes out at once.
//! - `env:<NAME>`: `NAME=<value>`, or `NAME unset`, on a line. `environment`: every variable,
//!   `NAME=value` per line (`env`). `git-config`: the `GIT_CONFIG_*` config of its environment,
//!   `key=value` per line.
//! - `pwd`: the folder it runs in. `stdin`: its stdin, copied to stdout until it ends (`cat`).
//! - `zeros:<count>`: that many NUL bytes.
//! - `sleep:<seconds>`.
//! - `holder:<pid file>`: starts a child that sleeps 30 s holding its output (`sleep 30 &`);
//!   `detached:<pid file>`: one with its output elsewhere (`sleep 30 >/dev/null 2>&1 &`). The
//!   child's pid goes in the file, with a newline. `wait`: waits for the children it started.
//! - `exit:<code>`: exits with `code` (0 after the last step).

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::{arguments, working_dir};

pub fn run() -> u8 {
    let mut children: Vec<Child> = Vec::new();
    for step in arguments() {
        let (name, value) = step.split_once(':').unwrap_or((step.as_str(), ""));
        match name {
            "print" => write_out(value.as_bytes()),
            "line" => write_out(format!("{value}\n").as_bytes()),
            "err" => {
                let mut stderr = io::stderr().lock();
                let _ = writeln!(stderr, "{value}");
            }
            "env" => write_out(
                env::var(value)
                    .map_or_else(
                        |_| format!("{value} unset\n"),
                        |found| format!("{value}={found}\n"),
                    )
                    .as_bytes(),
            ),
            "environment" => {
                let all: String = env::vars()
                    .map(|(name, value)| format!("{name}={value}\n"))
                    .collect();
                write_out(all.as_bytes());
            }
            "git-config" => write_out(git_config().as_bytes()),
            "pwd" => write_out(format!("{}\n", working_dir()).as_bytes()),
            "stdin" => {
                let _ = io::copy(&mut io::stdin().lock(), &mut io::stdout().lock());
            }
            "zeros" => write_out(&vec![0; value.parse().expect("a count")]),
            "sleep" => thread::sleep(Duration::from_secs_f64(value.parse().expect("seconds"))),
            "holder" | "detached" => {
                let mut child = Command::new(env::current_exe().expect("the program's path"));
                child
                    .env("TACK_FAKE_ROLE", "sleep")
                    .env("TACK_FAKE_SECONDS", "30");
                if name == "detached" {
                    child
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                }
                let child = child.spawn().expect("the child starts");
                fs::write(value, format!("{}\n", child.id())).expect("pid written");
                children.push(child);
            }
            "wait" => {
                for mut child in children.drain(..) {
                    let _ = child.wait();
                }
            }
            "exit" => return value.parse().expect("an exit code"),
            other => panic!("tack-fake steps: no step `{other}`"),
        }
    }
    0
}

fn write_out(bytes: &[u8]) {
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(bytes);
    let _ = stdout.flush();
}

/// `GIT_CONFIG_KEY_<n>=GIT_CONFIG_VALUE_<n>` lines for `n` below `GIT_CONFIG_COUNT`.
fn git_config() -> String {
    let count: usize = env::var("GIT_CONFIG_COUNT")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(0);
    (0..count)
        .map(|n| {
            let variable =
                |name: &str| env::var(format!("GIT_CONFIG_{name}_{n}")).unwrap_or_default();
            format!("{}={}\n", variable("KEY"), variable("VALUE"))
        })
        .collect()
}
