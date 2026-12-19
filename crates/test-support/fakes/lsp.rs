//! A tiny stdio language server for the Language module's tests (never a real one).
//!
//! Speaks the LSP base protocol (Content-Length framing) and answers:
//! - `initialize` → capabilities `{hoverProvider: true}`; `shutdown` → `null`;
//! - `exit` → exits 0 (unless `--stubborn`);
//! - `test/info` → `{pid, cwd, args, marker ($TACK_LSP_MARKER), home ($HOME)}`;
//! - `test/echo` → the notification `test/echoed` with the same params;
//! - `test/burst` → three notifications: two in one write, one split across writes with a
//!   Content-Type header;
//! - `test/flood` → `params.count` notifications `test/flooded {n, padding}`, `params.size`
//!   bytes of padding each, as fast as they are read;
//! - `test/spawnChild` → starts a child that sleeps 300 s and answers `{pid}`;
//! - `test/crash` → exits 3 at once.
//!
//! With `--stubborn` it ignores `exit` and the end of its input, and on Unix `SIGTERM` and
//! `SIGHUP` too: ignored signals stay ignored across `exec`, so it starts itself again through
//! `/bin/sh`'s `trap` (the same process). Every method received is appended to `methods.log` in
//! its working directory, one per line.

use std::env;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process;
use std::thread;
use std::time::Duration;

use crate::json::Json;
use crate::{append, arguments, sleeping_child, working_dir};

#[expect(
    clippy::zombie_processes,
    reason = "the child is the test's to end, as `sleep 300` was"
)]
pub fn run() -> u8 {
    let stubborn = arguments().iter().any(|argument| argument == "--stubborn");
    if stubborn {
        ignore_hang_ups();
    }
    eprintln!("fake-lsp: started");
    let log = Path::new(&working_dir()).join("methods.log");
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    while let Some(message) = read(&mut input) {
        let method = message.get("method").and_then(Json::as_str);
        append(&log, &format!("{}\n", method.unwrap_or("response")));
        let id = message.get("id").cloned().unwrap_or(Json::Null);
        let answer = |result: Json| {
            Json::object(vec![
                ("jsonrpc", Json::str("2.0")),
                ("id", id.clone()),
                ("result", result),
            ])
        };
        match method {
            Some("initialize") => send(
                &mut output,
                &answer(Json::object(vec![
                    (
                        "capabilities",
                        Json::object(vec![("hoverProvider", Json::Bool(true))]),
                    ),
                    (
                        "serverInfo",
                        Json::object(vec![("name", Json::str("fake-lsp"))]),
                    ),
                ])),
            ),
            Some("shutdown") => send(&mut output, &answer(Json::Null)),
            Some("exit") if !stubborn => return 0,
            Some("test/info") => send(&mut output, &answer(info())),
            Some("test/echo") => send(
                &mut output,
                &notification(
                    "test/echoed",
                    message.get("params").cloned().unwrap_or(Json::Null),
                ),
            ),
            Some("test/burst") => burst(&mut output),
            Some("test/flood") => {
                let params = message.get("params");
                let field = |name| {
                    params
                        .and_then(|params| params.get(name))
                        .and_then(Json::as_u64)
                };
                let padding = "x".repeat(usize::try_from(field("size").unwrap_or(0)).unwrap_or(0));
                for n in 0..field("count").unwrap_or(0) {
                    send(
                        &mut output,
                        &notification(
                            "test/flooded",
                            Json::object(vec![
                                ("n", Json::number(n)),
                                ("padding", Json::str(&padding)),
                            ]),
                        ),
                    );
                }
            }
            Some("test/spawnChild") => {
                let child = sleeping_child(300);
                send(
                    &mut output,
                    &answer(Json::object(vec![("pid", Json::number(child.id()))])),
                );
            }
            Some("test/crash") => process::exit(3),
            _ => {}
        }
    }
    append(&log, "eof\n");
    if stubborn {
        loop {
            thread::sleep(Duration::from_secs(1));
        }
    }
    0
}

fn info() -> Json {
    let optional = |name| env::var(name).map_or(Json::Null, |value| Json::str(&value));
    Json::object(vec![
        ("pid", Json::number(process::id())),
        ("cwd", Json::str(&working_dir())),
        (
            "args",
            Json::Array(
                arguments()
                    .iter()
                    .map(|argument| Json::str(argument))
                    .collect(),
            ),
        ),
        ("marker", optional("TACK_LSP_MARKER")),
        ("home", optional("HOME")),
    ])
}

fn notification(method: &str, params: Json) -> Json {
    Json::object(vec![
        ("jsonrpc", Json::str("2.0")),
        ("method", Json::str(method)),
        ("params", params),
    ])
}

fn frame(message: &Json, extra_header: &str) -> Vec<u8> {
    let body = message.to_string();
    let mut framed = format!("Content-Length: {}\r\n{extra_header}\r\n", body.len()).into_bytes();
    framed.extend_from_slice(body.as_bytes());
    framed
}

fn send(output: &mut impl Write, message: &Json) {
    let _ = output.write_all(&frame(message, ""));
    let _ = output.flush();
}

fn burst(output: &mut impl Write) {
    let message = |n: u32| notification("test/burst", Json::object(vec![("n", Json::number(n))]));
    let mut first_two = frame(&message(1), "");
    first_two.extend(frame(&message(2), ""));
    let _ = output.write_all(&first_two);
    let _ = output.flush();
    let third = frame(
        &message(3),
        "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n",
    );
    let _ = output.write_all(&third[..10]);
    let _ = output.flush();
    thread::sleep(Duration::from_millis(50));
    let _ = output.write_all(&third[10..]);
    let _ = output.flush();
}

/// The next message; `None` at the end of the input.
fn read(input: &mut impl BufRead) -> Option<Json> {
    let mut length: Option<usize> = None;
    loop {
        let mut line = Vec::new();
        if input.read_until(b'\n', &mut line).ok()? == 0 {
            return None;
        }
        let line = String::from_utf8_lossy(&line).trim().to_owned();
        if line.is_empty() {
            if length.is_none() {
                continue;
            }
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok();
        }
    }
    let mut body = vec![0; length?];
    input.read_exact(&mut body).ok()?;
    Json::parse(&String::from_utf8_lossy(&body))
}

/// On Unix, this same process again with `SIGTERM` and `SIGHUP` ignored (once).
#[cfg(unix)]
fn ignore_hang_ups() {
    use std::os::unix::process::CommandExt;

    if env::var_os("TACK_FAKE_STUBBORN").is_some() {
        return;
    }
    let program = env::args_os().next().expect("the name it was started as");
    let error = process::Command::new("/bin/sh")
        .arg("-c")
        .arg("trap '' TERM HUP; exec \"$0\" \"$@\"")
        .arg(program)
        .args(env::args_os().skip(1))
        .env("TACK_FAKE_STUBBORN", "1")
        .exec();
    panic!("cannot ignore hang-ups: {error}");
}

/// Windows has no signals: the app can only kill it.
#[cfg(not(unix))]
fn ignore_hang_ups() {}
