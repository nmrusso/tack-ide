//! Fake `gh` for the Pulls module's tests (never the real GitHub): records each call and answers
//! from files in the folder it runs in — `<kind>.json` on stdout, `<kind>.stderr`, `<kind>.code`
//! (exit code), `<kind>.sleep` (seconds), `<kind>.git` (runs git as `gh` does, into
//! `git-status`, and what limits git into `git-limits`), `<kind>.remotes` (lists git's remotes
//! as `gh` does, into `git-remotes`) — where `<kind>` is `pr` (`gh pr list`) or `threads`
//! (`gh api graphql`).

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::{append, arguments, print_line, variable, working_dir};

/// A config file that holds nothing.
const NO_CONFIG: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

pub fn run() -> u8 {
    let arguments = arguments();
    let all = arguments.join(" ");
    append(Path::new("calls"), &format!("{all}\n"));
    append(
        Path::new("environment"),
        &format!(
            "{}|{}|{}\n",
            working_dir(),
            variable("GH_PROMPT_DISABLED"),
            variable("GH_PAGER")
        ),
    );
    let kind = match (
        arguments.first().map(String::as_str),
        arguments.get(1).map(String::as_str),
    ) {
        (Some("pr"), Some("list")) => "pr",
        (Some("api"), Some("graphql")) => "threads",
        _ => {
            eprintln!("unexpected gh call: {all}");
            return 1;
        }
    };
    let file = |extension: &str| format!("{kind}.{extension}");
    if let Ok(seconds) = fs::read_to_string(file("sleep")) {
        let seconds: f64 = seconds.trim().parse().expect("seconds");
        thread::sleep(Duration::from_secs_f64(seconds));
    }
    if Path::new(&file("git")).exists() {
        if git_into(&["status", "--porcelain"], "git-status").is_none() {
            return 1;
        }
        let hooks = Command::new("git")
            .args(["config", "core.hooksPath"])
            .stderr(Stdio::inherit())
            .output()
            .expect("git runs");
        let hooks = String::from_utf8_lossy(&hooks.stdout)
            .trim_end_matches('\n')
            .to_owned();
        let protocol = env::var("GIT_ALLOW_PROTOCOL").unwrap_or_else(|_| "any".to_owned());
        fs::write("git-limits", format!("{hooks}|{protocol}\n")).expect("git-limits");
    }
    if Path::new(&file("remotes")).exists() && git_into(&["remote", "-v"], "git-remotes").is_none()
    {
        return 1;
    }
    if let Ok(stderr) = fs::read(file("stderr")) {
        let _ = io::stderr().write_all(&stderr);
    }
    if let Ok(json) = fs::read(file("json")) {
        let mut stdout = io::stdout().lock();
        let _ = stdout.write_all(&json);
        let _ = stdout.flush();
    }
    match fs::read_to_string(file("code")) {
        Ok(code) => code.trim().parse().expect("exit code"),
        Err(_) => 0,
    }
}

/// `git <args>` without the user's config, its stdout into `into`; `None` when it fails.
fn git_into(args: &[&str], into: &str) -> Option<()> {
    let output = Command::new("git")
        .args(args)
        .env("GIT_CONFIG_GLOBAL", NO_CONFIG)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stderr(Stdio::inherit())
        .output()
        .expect("git runs");
    fs::write(into, &output.stdout).expect("git's output written");
    output.status.success().then_some(())
}

/// Every branch has the open pull request #42, its checks passed.
pub fn pull_request_42() -> u8 {
    let arguments = arguments();
    if arguments.first().map(String::as_str) == Some("pr")
        && arguments.get(1).map(String::as_str) == Some("list")
    {
        print_line(
            r#"[{"number":42,"title":"Add login","url":"https://github.com/acme/app/pull/42","state":"OPEN","isDraft":false,"headRefName":"login","baseRefName":"main","statusCheckRollup":[],"reviewDecision":"APPROVED","mergeable":"MERGEABLE"}]"#,
        )
    } else {
        eprintln!("unexpected gh call: {}", arguments.join(" "));
        1
    }
}
