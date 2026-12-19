//! The folders and files a Claude tool call works on, for attributing work to a worktree
//! (TECHNICAL.md §3.5 Project, "Work delegated to a worktree"), in the order the call touches
//! them:
//!
//! - `Read`, `Edit`, `MultiEdit`, `Write`, `NotebookEdit`: `file_path` (`notebook_path`);
//! - `Grep`, `Glob`: `path`;
//! - `Bash`: the folder of each `cd <dir>` / `pushd <dir>` (relative to the one before; the
//!   hook's `cwd` first), each `git -C <dir>`, and every absolute path among the words of its
//!   commands (redirections and `--opt=/path` included). Quotes and escapes are honoured;
//!   words built at run time (`$VAR`, `$(…)`, `~`) are skipped, and so is a relative `cd` once
//!   the folder is unknown.
//!
//! Relative paths are resolved against the hook's `cwd`; without one they are dropped. Paths
//! are joined component by component (the system's separators), not normalized (`..` is left
//! for whoever compares them).
//!
//! On Windows Claude's `Bash` is Git Bash: a path there is also `C:/x` or `C:\x` (absolute, as
//! a word or an option's value) or `/c/x`, Git Bash's spelling of `C:\x`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::domain::types::claude_tool::ClaudeTool;
use crate::domain::types::claude_tool_use::ClaudeToolUse;

pub fn of(tool: &ClaudeToolUse, cwd: Option<&Path>) -> Vec<PathBuf> {
    let text = |key: &str| tool.tool_input.get(key).and_then(Value::as_str);
    let one = |raw: Option<&str>| raw.and_then(|raw| resolve(raw, cwd)).into_iter().collect();
    match tool.tool() {
        Some(ClaudeTool::Read | ClaudeTool::Edit | ClaudeTool::MultiEdit | ClaudeTool::Write) => {
            one(text("file_path"))
        }
        Some(ClaudeTool::NotebookEdit) => one(text("notebook_path").or_else(|| text("file_path"))),
        Some(ClaudeTool::Grep | ClaudeTool::Glob) => one(text("path")),
        Some(ClaudeTool::Bash) => text("command")
            .map(|command| of_shell(command, cwd))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// The paths a shell command line works on (see the module docs).
pub fn of_shell(command: &str, cwd: Option<&Path>) -> Vec<PathBuf> {
    let mut here = cwd.map(Path::to_path_buf);
    let mut paths = Vec::new();
    for words in commands(command) {
        let words: Vec<&str> = words
            .iter()
            .map(String::as_str)
            .skip_while(|word| is_assignment(word))
            .collect();
        match words.as_slice() {
            ["cd" | "pushd", dir, ..] => {
                here = known(dir).and_then(|dir| resolve(dir, here.as_deref()));
                paths.extend(here.clone());
            }
            ["git", rest @ ..] => {
                let mut rest = rest.iter();
                while let Some(word) = rest.next() {
                    if *word == "-C" {
                        if let Some(dir) = rest.next().and_then(|dir| known(dir)) {
                            paths.extend(resolve(dir, here.as_deref()));
                        }
                    } else {
                        paths.extend(absolute_in(word));
                    }
                }
            }
            words => paths.extend(words.iter().filter_map(|word| absolute_in(word))),
        }
    }
    paths
}

/// `raw` as an absolute path: as is when absolute, joined to `base` when relative.
fn resolve(raw: &str, base: Option<&Path>) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let path = from_shell(raw);
    if path.is_absolute() {
        Some(path.components().collect())
    } else {
        base.map(|base| {
            let mut joined = base.to_path_buf();
            joined.extend(path.components());
            joined
        })
    }
}

/// A shell word as a path of this system: on Windows Git Bash's `/c/x` is `C:/x`.
fn from_shell(word: &str) -> PathBuf {
    let mut chars = word.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some('/'), Some(drive), None | Some('/'))
            if cfg!(windows) && drive.is_ascii_alphabetic() =>
        {
            PathBuf::from(format!(
                "{}:/{}",
                drive.to_ascii_uppercase(),
                &word[2..].trim_start_matches('/')
            ))
        }
        _ => PathBuf::from(word),
    }
}

/// Whether `word` starts an absolute path: `/…`, or on Windows a drive (`C:/…`, `C:\…`).
fn is_absolute_word(word: &str) -> bool {
    let mut chars = word.chars();
    word.starts_with('/')
        || (cfg!(windows)
            && matches!(
                (chars.next(), chars.next(), chars.next()),
                (Some(drive), Some(':'), Some('/' | '\\')) if drive.is_ascii_alphabetic()
            ))
}

/// `word` unless it is built at run time (variables, command substitution, `~`, `-`).
fn known(word: &str) -> Option<&str> {
    let dynamic = word.contains('$') || word.contains('`') || word.starts_with('~') || word == "-";
    (!dynamic && !word.is_empty()).then_some(word)
}

/// The absolute path in a word: the word itself, after a redirection (`>/tmp/x`, `2>>/x`) or
/// an option's `=` (`--out=/x`).
fn absolute_in(word: &str) -> Option<PathBuf> {
    let word =
        word.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '<' | '>' | '&'));
    let candidate = if is_absolute_word(word) {
        word
    } else {
        word.split_once('=')
            .map(|(_, value)| value)
            .filter(|value| is_absolute_word(value))?
    };
    known(candidate).map(|candidate| {
        let path = from_shell(candidate);
        if path.is_absolute() {
            path.components().collect()
        } else {
            path
        }
    })
}

/// `NAME=value` before a command.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The words of each simple command in `line`: split on `;`, `&`, `|`, `(`, `)` and newlines
/// outside quotes, with quotes removed and escapes applied.
fn commands(line: &str) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = line.chars().peekable();
    let end_word = |word: &mut String, in_word: &mut bool, words: &mut Vec<String>| {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for c in chars.by_ref() {
                    if c == '\'' {
                        break;
                    }
                    word.push(c);
                }
            }
            '"' => {
                in_word = true;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => {
                            if let Some(next) = chars.next() {
                                if !matches!(next, '"' | '\\' | '$' | '`') {
                                    word.push('\\');
                                }
                                word.push(next);
                            }
                        }
                        c => word.push(c),
                    }
                }
            }
            '\\' => {
                in_word = true;
                if let Some(next) = chars.next().filter(|next| *next != '\n') {
                    word.push(next);
                }
            }
            ';' | '&' | '|' | '(' | ')' | '\n' => {
                // `2>&1` and `&>` stay words.
                if c == '&' && (word.ends_with('>') || chars.peek() == Some(&'>')) {
                    in_word = true;
                    word.push(c);
                    continue;
                }
                end_word(&mut word, &mut in_word, &mut words);
                if !words.is_empty() {
                    commands.push(std::mem::take(&mut words));
                }
            }
            c if c.is_whitespace() => end_word(&mut word, &mut in_word, &mut words),
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    end_word(&mut word, &mut in_word, &mut words);
    if !words.is_empty() {
        commands.push(words);
    }
    commands
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use test_support::{abs, abs_path};

    use super::*;

    const CWD: &str = "/work/app";

    /// `unix` as Claude's shell writes it here: itself on Unix, `C:/…` in Git Bash on Windows.
    fn sh(unix: &str) -> String {
        abs(unix).replace('\\', "/")
    }

    fn tool(name: &str, input: Value) -> ClaudeToolUse {
        ClaudeToolUse {
            tool_name: name.to_owned(),
            tool_use_id: None,
            tool_input: input,
            subagent: None,
            paths: Vec::new(),
        }
    }

    fn paths(name: &str, input: Value) -> Vec<PathBuf> {
        of(&tool(name, input), Some(&abs_path(CWD)))
    }

    fn bash(command: &str) -> Vec<String> {
        paths("Bash", json!({ "command": command }))
            .into_iter()
            .map(|path| path.display().to_string())
            .collect()
    }

    #[test]
    fn file_tools_name_their_file() {
        for name in ["Read", "Edit", "MultiEdit", "Write"] {
            assert_eq!(
                paths(name, json!({ "file_path": abs("/work/app/src/a.rs") })),
                [abs_path("/work/app/src/a.rs")],
                "{name}"
            );
        }
        assert_eq!(
            paths("NotebookEdit", json!({ "notebook_path": "nb.ipynb" })),
            [abs_path("/work/app/nb.ipynb")]
        );
    }

    #[test]
    fn search_tools_name_their_folder() {
        assert_eq!(
            paths("Grep", json!({ "pattern": "x", "path": abs("/wt/x/src") })),
            [abs_path("/wt/x/src")]
        );
        assert_eq!(
            paths("Glob", json!({ "pattern": "**/*.rs", "path": "crates" })),
            [abs_path("/work/app/crates")]
        );
        assert!(paths("Grep", json!({ "pattern": "x" })).is_empty());
    }

    #[test]
    fn other_tools_and_missing_inputs_name_nothing() {
        assert!(paths("WebFetch", json!({ "url": "https://x/y" })).is_empty());
        assert!(paths("Read", Value::Null).is_empty());
        assert!(paths("Read", json!({ "file_path": 3 })).is_empty());
    }

    #[test]
    fn relative_paths_need_a_cwd() {
        let read = tool("Read", json!({ "file_path": "src/a.rs" }));
        assert!(of(&read, None).is_empty());
        let bash = tool("Bash", json!({ "command": "cd sub && ls /abs" }));
        assert_eq!(of(&bash, None), [PathBuf::from("/abs")]);
    }

    #[test]
    fn cd_follows_the_folder_relative_to_the_one_before() {
        assert_eq!(
            bash("cd .claude/worktrees/x && cargo test"),
            [abs("/work/app/.claude/worktrees/x")]
        );
        assert_eq!(
            bash(&format!("cd {} && cd x; pushd y", sh("/wt"))),
            [abs("/wt"), abs("/wt/x"), abs("/wt/x/y")]
        );
    }

    #[test]
    fn a_folder_known_only_at_run_time_stops_relative_cds() {
        assert!(bash("cd $WT && cd sub").is_empty());
        assert!(bash("cd ~/code && cd -").is_empty());
        assert_eq!(
            bash(&format!("cd \"$X\" && cd {}", sh("/abs"))),
            [abs("/abs")]
        );
    }

    #[test]
    fn git_dash_c_names_its_folder() {
        assert_eq!(
            bash(&format!(
                "git -C .claude/worktrees/y status && git -C {} log",
                sh("/wt/z")
            )),
            [abs("/work/app/.claude/worktrees/y"), abs("/wt/z")]
        );
        assert_eq!(
            bash("git worktree add .claude/worktrees/n -b n"),
            Vec::<String>::new(),
            "relative words other than cd / -C targets are not paths"
        );
        assert_eq!(
            bash(&format!(
                "git worktree add {}",
                sh("/work/app/.claude/worktrees/n")
            )),
            [abs("/work/app/.claude/worktrees/n")]
        );
    }

    #[test]
    fn absolute_words_redirections_and_option_values_are_paths() {
        assert_eq!(
            bash("cat /wt/x/a.rs > /tmp/out 2>&1 | grep -r foo --include=*.rs --dir=/wt/y"),
            ["/wt/x/a.rs", "/tmp/out", "/wt/y"]
        );
        assert_eq!(bash("echo hi >/wt/log"), ["/wt/log"]);
    }

    #[test]
    fn quotes_and_escapes_are_honoured() {
        assert_eq!(
            bash(&format!(
                r#"cd '{}' && cat "{}" {}\ g"#,
                sh("/wt/a b"),
                sh("/wt/c d/e.rs"),
                sh("/wt/f")
            )),
            [abs("/wt/a b"), abs("/wt/c d/e.rs"), abs("/wt/f g")]
        );
        assert_eq!(bash("echo 'a; cd /nope'"), Vec::<String>::new());
    }

    #[test]
    fn assignments_before_a_command_and_subshells_are_seen_through() {
        assert_eq!(
            bash(&format!(
                "RUST_LOG=debug cd {} && (cd sub && make)",
                sh("/wt/x")
            )),
            [abs("/wt/x"), abs("/wt/x/sub")]
        );
    }

    #[test]
    fn several_lines_are_several_commands() {
        assert_eq!(
            bash(&format!("cd {}\nls\ncd y", sh("/wt/x"))),
            [abs("/wt/x"), abs("/wt/x/y")]
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Windows only: Git Bash's drive paths")]
    fn on_windows_git_bash_drive_paths_are_the_drives_paths() {
        assert_eq!(
            bash(r"cd /c/wt/x && cat 'D:\notes\a.md' --out=c:/tmp/o && cd /d"),
            [r"C:\wt\x", r"D:\notes\a.md", r"c:\tmp\o", r"D:\"]
        );
    }
}
