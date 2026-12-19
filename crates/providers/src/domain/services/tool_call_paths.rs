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
//! are joined, not normalized (`..` is left for whoever compares them).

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
    let path = Path::new(raw);
    if path.is_absolute() {
        Some(path.to_path_buf())
    } else {
        base.map(|base| base.join(path))
    }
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
    let candidate = if word.starts_with('/') {
        word
    } else {
        word.split_once('=')
            .map(|(_, value)| value)
            .filter(|value| value.starts_with('/'))?
    };
    known(candidate).map(PathBuf::from)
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

    use super::*;

    const CWD: &str = "/work/app";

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
        of(&tool(name, input), Some(Path::new(CWD)))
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
                paths(name, json!({ "file_path": "/work/app/src/a.rs" })),
                [PathBuf::from("/work/app/src/a.rs")],
                "{name}"
            );
        }
        assert_eq!(
            paths("NotebookEdit", json!({ "notebook_path": "nb.ipynb" })),
            [PathBuf::from("/work/app/nb.ipynb")]
        );
    }

    #[test]
    fn search_tools_name_their_folder() {
        assert_eq!(
            paths("Grep", json!({ "pattern": "x", "path": "/wt/x/src" })),
            [PathBuf::from("/wt/x/src")]
        );
        assert_eq!(
            paths("Glob", json!({ "pattern": "**/*.rs", "path": "crates" })),
            [PathBuf::from("/work/app/crates")]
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
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn cd_follows_the_folder_relative_to_the_one_before() {
        assert_eq!(
            bash("cd .claude/worktrees/x && cargo test"),
            ["/work/app/.claude/worktrees/x"]
        );
        assert_eq!(bash("cd /wt && cd x; pushd y"), ["/wt", "/wt/x", "/wt/x/y"]);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_folder_known_only_at_run_time_stops_relative_cds() {
        assert!(bash("cd $WT && cd sub").is_empty());
        assert!(bash("cd ~/code && cd -").is_empty());
        assert_eq!(bash("cd \"$X\" && cd /abs"), ["/abs"]);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn git_dash_c_names_its_folder() {
        assert_eq!(
            bash("git -C .claude/worktrees/y status && git -C /wt/z log"),
            ["/work/app/.claude/worktrees/y", "/wt/z"]
        );
        assert_eq!(
            bash("git worktree add .claude/worktrees/n -b n"),
            Vec::<String>::new(),
            "relative words other than cd / -C targets are not paths"
        );
        assert_eq!(
            bash("git worktree add /work/app/.claude/worktrees/n"),
            ["/work/app/.claude/worktrees/n"]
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
            bash(r#"cd '/wt/a b' && cat "/wt/c d/e.rs" /wt/f\ g"#),
            ["/wt/a b", "/wt/c d/e.rs", "/wt/f g"]
        );
        assert_eq!(bash("echo 'a; cd /nope'"), Vec::<String>::new());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn assignments_before_a_command_and_subshells_are_seen_through() {
        assert_eq!(
            bash("RUST_LOG=debug cd /wt/x && (cd sub && make)"),
            ["/wt/x", "/wt/x/sub"]
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn several_lines_are_several_commands() {
        assert_eq!(bash("cd /wt/x\nls\ncd y"), ["/wt/x", "/wt/x/y"]);
    }
}
