//! Domain service: the command line that starts a provider session (TECHNICAL.md §3.5 Provider).
//!
//! New sessions:
//! - Claude: `claude --session-id <uuid> [--name <name>] [--settings <hooks file or json>]`. The
//!   app chooses the id, so it never has to be discovered; the name is passed only when it is not
//!   blank. With an `ActivityHook`, `--settings` subscribes every event in
//!   `ClaudeHook::SUBSCRIBED_EVENTS` to the hook program and `TACK_HOOK_SOCKET` goes in the
//!   environment. `--settings` adds to the user's own settings and hooks; it never replaces them
//!   (verified on `claude 2.1.346`, TECHNICAL.md §3.5 Provider). It names the hook's settings file
//!   when it has one (`ActivityHook::settings_file`, written by whoever plans the launch with
//!   [`claude_hook_settings`]), else holds the JSON.
//! - Codex: plain `codex` (it takes no session id or name at launch). With an `ActivityHook`,
//!   `-c notify=['<hook program>','codex']` makes Codex run the hook program after every turn
//!   (`agent-turn-complete`, the JSON as its last argument), with `TACK_HOOK_SOCKET` in the
//!   environment. It overrides a `notify` of the user's `~/.codex/config.toml` for this session
//!   only (Codex takes one `notify` program). TOML literal strings (`'…'`, no escapes, so a
//!   Windows path's backslashes stay as they are) and no space: no `"`, so a batch file (npm's
//!   `codex.cmd`) can be started with it; a path that holds a `'` takes a basic string.
//!
//! Resumed sessions (the CLI's own session, conversation included):
//! - Claude: `claude --resume <uuid> [--name <name>] [--settings <hooks json>]`.
//! - Codex: `codex [-c notify=[…]] resume <id>` (the id bound from its rollout file; no name).
//!   The `-c` override goes before the subcommand (root config overrides apply to it).
//!
//! With an `ActivityHook`, a resumed session reports its activity as a new one does.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::domain::model::activity_hook::{ActivityHook, HookRun};
use crate::domain::model::launch_options::LaunchOptions;
use crate::domain::types::claude_hook::ClaudeHook;
use crate::domain::types::claude_permission_request::ClaudePermissionRequest;
use crate::domain::types::launch_mode::LaunchMode;
use crate::domain::types::planned_launch::PlannedLaunch;
use crate::domain::types::provider_error::ProviderError;
use crate::domain::types::provider_kind::ProviderKind;

/// Claude's limit for one hook run. `tack-hook` gives up well before (it never blocks
/// Claude); this is only a backstop.
pub const HOOK_TIMEOUT_SECS: u64 = 10;

/// Claude's limit for the `PermissionRequest` hook, which waits for the user's decision in
/// the app (`tack-hook` gives up after 1 h). The CLI's own prompt is on screen
/// meanwhile and whichever answers first wins; a background subagent's shows only once the hook
/// ended (TECHNICAL.md §3.5 Provider, "Decisions").
pub const DECISION_HOOK_TIMEOUT_SECS: u64 = ClaudePermissionRequest::DECISION_WAIT.as_secs() + 60;

/// The command line of `mode`: a new session, or the resume of `session_id`.
pub fn plan(
    mode: LaunchMode,
    kind: ProviderKind,
    binary: PathBuf,
    cwd: PathBuf,
    session_id: Option<&str>,
    name: Option<&str>,
    hook: Option<&ActivityHook>,
) -> Result<PlannedLaunch, ProviderError> {
    match mode {
        LaunchMode::New => new_session(kind, binary, cwd, session_id, name, hook),
        LaunchMode::Resume => {
            let session_id = session_id.ok_or(ProviderError::MissingSessionId(kind))?;
            resume_session(kind, binary, cwd, session_id, name, hook)
        }
    }
}

pub fn resume_session(
    kind: ProviderKind,
    binary: PathBuf,
    cwd: PathBuf,
    session_id: &str,
    name: Option<&str>,
    hook: Option<&ActivityHook>,
) -> Result<PlannedLaunch, ProviderError> {
    ensure_absolute(&cwd)?;
    let mut env = Vec::new();
    let args = match kind {
        ProviderKind::Claude => {
            let mut args = vec!["--resume".to_owned(), claude_session_id(session_id)?];
            args.extend(claude_name(name));
            if let Some(hook) = hook {
                args.extend(["--settings".to_owned(), claude_settings_argument(hook)]);
                env.push(hook.env());
            }
            args
        }
        ProviderKind::Codex => {
            let session_id = session_id.trim();
            if session_id.is_empty() {
                return Err(ProviderError::MissingSessionId(ProviderKind::Codex));
            }
            let mut args = Vec::new();
            if let Some(hook) = hook {
                args.extend(["-c".to_owned(), codex_notify_config(hook)]);
                env.push(hook.env());
            }
            args.extend(["resume".to_owned(), session_id.to_owned()]);
            args
        }
    };
    Ok(PlannedLaunch {
        program: binary,
        args,
        env,
        cwd,
    })
}

pub fn new_session(
    kind: ProviderKind,
    binary: PathBuf,
    cwd: PathBuf,
    session_id: Option<&str>,
    name: Option<&str>,
    hook: Option<&ActivityHook>,
) -> Result<PlannedLaunch, ProviderError> {
    ensure_absolute(&cwd)?;
    let mut env = Vec::new();
    let args = match kind {
        ProviderKind::Claude => {
            let mut args = new_claude_session(session_id, name)?;
            if let Some(hook) = hook {
                args.extend(["--settings".to_owned(), claude_settings_argument(hook)]);
                env.push(hook.env());
            }
            args
        }
        ProviderKind::Codex => {
            let mut args = new_codex_session(session_id)?;
            if let Some(hook) = hook {
                args.extend(["-c".to_owned(), codex_notify_config(hook)]);
                env.push(hook.env());
            }
            args
        }
    };
    Ok(PlannedLaunch {
        program: binary,
        args,
        env,
        cwd,
    })
}

fn new_claude_session(
    session_id: Option<&str>,
    name: Option<&str>,
) -> Result<Vec<String>, ProviderError> {
    let session_id = session_id.ok_or(ProviderError::MissingSessionId(ProviderKind::Claude))?;
    let mut args = vec!["--session-id".to_owned(), claude_session_id(session_id)?];
    args.extend(claude_name(name));
    Ok(args)
}

/// `planned` (from `plan`) with the session's launch options: their flags (Codex resume:
/// after `resume`, before the session id) then the extra arguments, last. Refused when the
/// options are another provider's.
pub fn with_options(
    mut planned: PlannedLaunch,
    mode: LaunchMode,
    kind: ProviderKind,
    options: &LaunchOptions,
) -> Result<PlannedLaunch, ProviderError> {
    if options.provider() != kind {
        return Err(ProviderError::LaunchOptionsOfAnotherProvider {
            provider: kind,
            options: options.provider(),
        });
    }
    let flags = options.flags();
    let resumed_codex = mode == LaunchMode::Resume && kind == ProviderKind::Codex;
    match planned.args.iter().position(|arg| arg == "resume") {
        Some(resume) if resumed_codex => {
            planned.args.splice(resume + 1..resume + 1, flags);
        }
        _ => planned.args.extend(flags),
    }
    planned.args.extend(options.extra_args().iter().cloned());
    Ok(planned)
}

/// Claude session ids are UUIDs, written in canonical form.
fn claude_session_id(session_id: &str) -> Result<String, ProviderError> {
    Uuid::parse_str(session_id.trim())
        .map(|id| id.to_string())
        .map_err(|_| ProviderError::InvalidSessionId(session_id.to_owned()))
}

/// `--name <name>`, only when the name is not blank (trimmed).
fn claude_name(name: Option<&str>) -> Vec<String> {
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| vec!["--name".to_owned(), name.to_owned()])
        .unwrap_or_default()
}

fn ensure_absolute(cwd: &std::path::Path) -> Result<(), ProviderError> {
    if cwd.is_absolute() {
        Ok(())
    } else {
        Err(ProviderError::RelativeWorkingDirectory(
            cwd.display().to_string(),
        ))
    }
}

/// `{"hooks": {"<Event>": [{"hooks": [{"type": "command", "command": …, "timeout": …}]}]}}`
/// for every subscribed event. No `matcher`: every tool and notification matches; except
/// `PermissionRequest`, which takes one (`*`, every tool) and waits for the app's decision
/// (`DECISION_HOOK_TIMEOUT_SECS`). `command` is a shell command line (`HookRun::Shell`), or the
/// program alone with `"args": ["claude"]` (`HookRun::Exec`, no shell).
pub fn claude_hook_settings(hook: &ActivityHook) -> String {
    let command = |timeout: u64| match hook.run() {
        HookRun::Shell => json!({
            "type": "command",
            "command": hook.command(ProviderKind::Claude),
            "timeout": timeout,
        }),
        HookRun::Exec => {
            let [program, provider] = hook.argv(ProviderKind::Claude);
            json!({
                "type": "command",
                "command": program,
                "args": [provider],
                "timeout": timeout,
            })
        }
    };
    let handler = json!([{ "hooks": [command(HOOK_TIMEOUT_SECS)] }]);
    let decision_handler = json!([{
        "matcher": "*",
        "hooks": [command(DECISION_HOOK_TIMEOUT_SECS)],
    }]);
    let hooks: Map<String, Value> = ClaudeHook::SUBSCRIBED_EVENTS
        .iter()
        .map(|event| {
            let handler = if *event == ClaudeHook::PERMISSION_REQUEST {
                decision_handler.clone()
            } else {
                handler.clone()
            };
            ((*event).to_owned(), handler)
        })
        .collect();
    json!({ "hooks": hooks }).to_string()
}

/// `--settings`' value: the hook's settings file, when it has one, else the settings' JSON.
fn claude_settings_argument(hook: &ActivityHook) -> String {
    hook.settings_file().map_or_else(
        || claude_hook_settings(hook),
        |file| file.to_string_lossy().into_owned(),
    )
}

/// `notify=['<hook program>','codex']`, a TOML override (`-c`) of Codex's `notify`: Codex
/// runs that program after each turn with the notification's JSON as one more argument.
fn codex_notify_config(hook: &ActivityHook) -> String {
    let argv: Vec<String> = hook
        .argv(ProviderKind::Codex)
        .iter()
        .map(|arg| toml_string(arg))
        .collect();
    format!("notify=[{}]", argv.join(","))
}

fn new_codex_session(session_id: Option<&str>) -> Result<Vec<String>, ProviderError> {
    match session_id {
        Some(_) => Err(ProviderError::SessionIdNotSupported(ProviderKind::Codex)),
        None => Ok(Vec::new()),
    }
}

/// A TOML string of `text`: a literal one (`'text'`, taken as it is) when it holds no `'` nor
/// control character, else a basic one.
fn toml_string(text: &str) -> String {
    if text.contains('\'') || text.chars().any(char::is_control) {
        toml_basic_string(text)
    } else {
        format!("'{text}'")
    }
}

/// A TOML basic string: quoted, with `"`, `\\` and control characters escaped.
fn toml_basic_string(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            control if control.is_control() => {
                // Writing to a `String` cannot fail.
                let _ = write!(quoted, "\\u{:04X}", u32::from(control));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests;
