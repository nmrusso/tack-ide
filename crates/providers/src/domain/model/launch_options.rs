use crate::domain::types::provider_error::ProviderError;
use crate::domain::types::provider_kind::ProviderKind;

/// Claude's `--permission-mode` (verified on `claude 2.1.346 --help`). `Default` passes no
/// flag (the user's own settings decide).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClaudePermissionMode {
    #[default]
    Default,
    AcceptEdits,
    Plan,
    Auto,
    DontAsk,
    BypassPermissions,
}

impl ClaudePermissionMode {
    /// The flag's value; `None` for `Default`.
    fn flag_value(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::AcceptEdits => Some("acceptEdits"),
            Self::Plan => Some("plan"),
            Self::Auto => Some("auto"),
            Self::DontAsk => Some("dontAsk"),
            Self::BypassPermissions => Some("bypassPermissions"),
        }
    }
}

/// Claude's `--effort` (`claude 2.1.346`: low, medium, high, xhigh, max).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaudeEffort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl ClaudeEffort {
    fn flag_value(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }
}

/// Codex's `-s/--sandbox` (`codex 0.169.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexSandbox {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

impl CodexSandbox {
    fn flag_value(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
            Self::DangerFullAccess => "danger-full-access",
        }
    }
}

/// Codex's `-a/--ask-for-approval` (`codex 0.169.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexApproval {
    OnRequest,
    Never,
}

impl CodexApproval {
    fn flag_value(self) -> &'static str {
        match self {
            Self::OnRequest => "on-request",
            Self::Never => "never",
        }
    }
}

/// How Claude is launched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClaudeLaunchOptions {
    pub permission_mode: ClaudePermissionMode,
    /// `--model` (an alias like `opus` or a full model name).
    pub model: Option<String>,
    pub effort: Option<ClaudeEffort>,
    /// Passed as they are, each its own argument, after the app's own.
    pub extra_args: Vec<String>,
}

/// How Codex is launched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodexLaunchOptions {
    pub sandbox: Option<CodexSandbox>,
    pub approval: Option<CodexApproval>,
    /// `-m`.
    pub model: Option<String>,
    /// `--dangerously-bypass-approvals-and-sandbox` (then `sandbox` and `approval` are not
    /// passed).
    pub bypass_approvals_and_sandbox: bool,
    /// Passed as they are, each its own argument, after the app's own.
    pub extra_args: Vec<String>,
}

/// The CLI options a session is launched with, chosen when it is created and reused when it
/// restarts or resumes. Every value goes to the CLI as its own argument (never through a
/// shell); `validated` refuses what could not be one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchOptions {
    Claude(ClaudeLaunchOptions),
    Codex(CodexLaunchOptions),
}

impl LaunchOptions {
    /// Most extra arguments accepted.
    pub const MAX_EXTRA_ARGS: usize = 32;
    /// Longest extra argument, in characters.
    pub const MAX_ARG_CHARS: usize = 1_000;
    /// Longest model name, in characters.
    pub const MAX_MODEL_CHARS: usize = 100;

    /// The provider's own defaults: no option passed.
    pub fn default_for(provider: ProviderKind) -> Self {
        match provider {
            ProviderKind::Claude => Self::Claude(ClaudeLaunchOptions::default()),
            ProviderKind::Codex => Self::Codex(CodexLaunchOptions::default()),
        }
    }

    pub fn provider(&self) -> ProviderKind {
        match self {
            Self::Claude(_) => ProviderKind::Claude,
            Self::Codex(_) => ProviderKind::Codex,
        }
    }

    /// Whether it lets the agent act without asking or outside a sandbox: Claude's
    /// `bypassPermissions`, Codex's `danger-full-access` or the bypass of approvals and sandbox,
    /// chosen as an option or passed among the extra arguments:
    ///
    /// - Claude: `--dangerously-skip-permissions`, or `--permission-mode` with the value
    ///   `bypassPermissions` (the next argument, or `--permission-mode=bypassPermissions`);
    /// - Codex: `--dangerously-bypass-approvals-and-sandbox`, or `-s`/`--sandbox` with the value
    ///   `danger-full-access` (the next argument, `--sandbox=…`, `-s=…` or `-sdanger-full-access`),
    ///   or a `-c`/`--config` override `sandbox_mode=danger-full-access` (in the forms of the
    ///   reserved `notify` override; key and value trimmed, the value bare or quoted with `"…"`
    ///   or `'…'`).
    ///
    /// A flag counts as written exactly (or as `<flag>=<anything>` for the two boolean ones).
    pub fn is_dangerous(&self) -> bool {
        match self {
            Self::Claude(options) => {
                options.permission_mode == ClaudePermissionMode::BypassPermissions
                    || has_switch(&options.extra_args, "--dangerously-skip-permissions")
                    || has_value(
                        &options.extra_args,
                        "--permission-mode",
                        None,
                        ClaudePermissionMode::BypassPermissions
                            .flag_value()
                            .unwrap_or_default(),
                    )
            }
            Self::Codex(options) => {
                options.bypass_approvals_and_sandbox
                    || options.sandbox == Some(CodexSandbox::DangerFullAccess)
                    || has_switch(
                        &options.extra_args,
                        "--dangerously-bypass-approvals-and-sandbox",
                    )
                    || has_value(
                        &options.extra_args,
                        "--sandbox",
                        Some("-s"),
                        CodexSandbox::DangerFullAccess.flag_value(),
                    )
                    || has_codex_full_access_override(&options.extra_args)
            }
        }
    }

    /// The same options, checked: a model is trimmed (blank means none), at most
    /// `MAX_MODEL_CHARS`, without control characters and not starting with `-`; at most
    /// `MAX_EXTRA_ARGS` extra arguments, each non-empty, at most `MAX_ARG_CHARS`, without NUL,
    /// and none that repeats what the app passes itself (`ReservedLaunchArgument`):
    ///
    /// - Claude: `--session-id`, `--resume`/`-r`, `--continue`/`-c`, `--fork-session`,
    ///   `--settings`, `--name`/`-n`;
    /// - Codex: a `-c`/`--config` override of `notify` (the key before `=`, trimmed, is
    ///   `notify` or starts with `notify.`), and `resume` / `--last`.
    ///
    /// A long flag matches written exactly or as `<flag>=<value>`; a short one matches any
    /// argument that starts with it (`-r`, `-rVALUE`), not one that only contains it in a
    /// cluster (`-xr`).
    ///
    /// # Errors
    ///
    /// `ReservedLaunchArgument` for an argument the app passes itself; a `ProviderError` for any
    /// other rule above that the options break.
    pub fn validated(self) -> Result<Self, ProviderError> {
        Ok(match self {
            Self::Claude(mut options) => {
                options.model = model(options.model)?;
                extra_args(&options.extra_args)?;
                reserved(&options.extra_args, &CLAUDE_RESERVED, |_| None)?;
                Self::Claude(options)
            }
            Self::Codex(mut options) => {
                options.model = model(options.model)?;
                extra_args(&options.extra_args)?;
                reserved(&options.extra_args, &CODEX_RESERVED, codex_notify_override)?;
                Self::Codex(options)
            }
        })
    }

    /// The flags these options add (the extra arguments not included).
    pub fn flags(&self) -> Vec<String> {
        let mut flags = Vec::new();
        let mut push = |flag: &str, value: &str| {
            flags.push(flag.to_owned());
            flags.push(value.to_owned());
        };
        match self {
            Self::Claude(options) => {
                if let Some(mode) = options.permission_mode.flag_value() {
                    push("--permission-mode", mode);
                }
                if let Some(model) = &options.model {
                    push("--model", model);
                }
                if let Some(effort) = options.effort {
                    push("--effort", effort.flag_value());
                }
            }
            Self::Codex(options) => {
                if !options.bypass_approvals_and_sandbox {
                    if let Some(sandbox) = options.sandbox {
                        push("-s", sandbox.flag_value());
                    }
                    if let Some(approval) = options.approval {
                        push("-a", approval.flag_value());
                    }
                }
                if let Some(model) = &options.model {
                    push("-m", model);
                }
                if options.bypass_approvals_and_sandbox {
                    flags.push("--dangerously-bypass-approvals-and-sandbox".to_owned());
                }
            }
        }
        flags
    }

    pub fn extra_args(&self) -> &[String] {
        match self {
            Self::Claude(options) => &options.extra_args,
            Self::Codex(options) => &options.extra_args,
        }
    }
}

/// What the app passes Claude itself (`launch_plan`) or that would replace the session it
/// launches: never an extra argument.
const CLAUDE_RESERVED: [&str; 9] = [
    "--session-id",
    "--resume",
    "-r",
    "--continue",
    "-c",
    "--fork-session",
    "--settings",
    "--name",
    "-n",
];

/// What the app passes Codex itself (`resume`), or that would pick another session to resume.
/// Its `-c notify=…` is checked by `codex_notify_override`.
const CODEX_RESERVED: [&str; 2] = ["resume", "--last"];

/// Whether `arg` is `flag`: a long flag (or a word) written exactly or as `<flag>=<value>`; a
/// short one (`-x`) also with its value attached (`-xVALUE`).
fn is_flag(arg: &str, flag: &str) -> bool {
    let is_short = flag.len() == 2 && flag.starts_with('-') && !flag.starts_with("--");
    if is_short {
        return arg.starts_with(flag);
    }
    arg == flag
        || arg
            .strip_prefix(flag)
            .is_some_and(|rest| rest.starts_with('=') && flag.starts_with("--"))
}

/// Refuses the first of `args` that is one of `flags`, or that `special` (given the argument
/// and the one after it) names.
fn reserved(
    args: &[String],
    flags: &[&str],
    special: impl Fn(&[String]) -> Option<String>,
) -> Result<(), ProviderError> {
    for (index, arg) in args.iter().enumerate() {
        if let Some(flag) = flags.iter().find(|flag| is_flag(arg, flag)) {
            return Err(ProviderError::ReservedLaunchArgument((*flag).to_owned()));
        }
        if let Some(flag) = special(&args[index..]) {
            return Err(ProviderError::ReservedLaunchArgument(flag));
        }
    }
    Ok(())
}

/// A Codex config override starting at `args[0]`: `-c KEY=VALUE` / `--config KEY=VALUE` (or
/// `--config=…`, `-c=…`, `-cKEY=…`). Returns the key (before the first `=`, trimmed) and the
/// value (after it, trimmed; empty without `=`).
fn codex_config_override(args: &[String]) -> Option<(&str, &str)> {
    let arg = args.first()?;
    let setting = match arg.as_str() {
        "-c" | "--config" => args.get(1)?.as_str(),
        _ => arg
            .strip_prefix("--config=")
            .or_else(|| {
                arg.strip_prefix("-c")
                    .filter(|_| !arg.starts_with("--"))
                    .map(|rest| rest.strip_prefix('=').unwrap_or(rest))
            })
            .filter(|setting| !setting.is_empty())?,
    };
    let (key, value) = setting.split_once('=').unwrap_or((setting, ""));
    Some((key.trim(), value.trim()))
}

/// `-c notify=…` (any form of `codex_config_override`): a Codex config override of `notify`,
/// the app's activity hook. `args[0]` is the argument looked at.
fn codex_notify_override(args: &[String]) -> Option<String> {
    let (key, _) = codex_config_override(args)?;
    (key == "notify" || key.starts_with("notify.")).then(|| "-c notify".to_owned())
}

/// Whether `args` override Codex's `sandbox_mode` to `danger-full-access` (any form of
/// `codex_config_override`; the value bare, or quoted with `"…"` or `'…'`).
fn has_codex_full_access_override(args: &[String]) -> bool {
    (0..args.len()).any(|index| {
        codex_config_override(&args[index..]).is_some_and(|(key, value)| {
            key == "sandbox_mode" && unquoted(value) == CodexSandbox::DangerFullAccess.flag_value()
        })
    })
}

/// `value` without one pair of surrounding matching quotes (`"…"` or `'…'`).
fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|quote| {
            value
                .strip_prefix(*quote)
                .and_then(|rest| rest.strip_suffix(*quote))
        })
        .unwrap_or(value)
}

/// Whether the boolean `flag` is among `args` (as `flag` or `flag=…`).
fn has_switch(args: &[String], flag: &str) -> bool {
    args.iter().any(|arg| is_flag(arg, flag))
}

/// Whether `long` (or `short`) is among `args` with the value `value`: the next argument,
/// `long=value`, `short=value` or `short` + `value`.
fn has_value(args: &[String], long: &str, short: Option<&str>, value: &str) -> bool {
    args.iter().enumerate().any(|(index, arg)| {
        let next_is_value = || args.get(index + 1).is_some_and(|next| next == value);
        if arg == long || short.is_some_and(|short| arg == short) {
            return next_is_value();
        }
        let attached = |flag: &str| {
            arg.strip_prefix(flag)
                .map(|rest| rest.strip_prefix('=').unwrap_or(rest))
                .is_some_and(|rest| rest == value)
        };
        arg.strip_prefix(long)
            .and_then(|rest| rest.strip_prefix('='))
            .is_some_and(|rest| rest == value)
            || short.is_some_and(attached)
    })
}

fn invalid(reason: impl Into<String>) -> ProviderError {
    ProviderError::InvalidLaunchOptions(reason.into())
}

fn model(model: Option<String>) -> Result<Option<String>, ProviderError> {
    let Some(model) = model.map(|model| model.trim().to_owned()) else {
        return Ok(None);
    };
    if model.is_empty() {
        return Ok(None);
    }
    if model.chars().count() > LaunchOptions::MAX_MODEL_CHARS {
        return Err(invalid(format!(
            "a model name has at most {} characters",
            LaunchOptions::MAX_MODEL_CHARS
        )));
    }
    if model.starts_with('-') || model.chars().any(char::is_control) {
        return Err(invalid(format!("`{model}` is not a model name")));
    }
    Ok(Some(model))
}

fn extra_args(args: &[String]) -> Result<(), ProviderError> {
    if args.len() > LaunchOptions::MAX_EXTRA_ARGS {
        return Err(invalid(format!(
            "at most {} extra arguments",
            LaunchOptions::MAX_EXTRA_ARGS
        )));
    }
    for arg in args {
        if arg.is_empty() {
            return Err(invalid("an extra argument cannot be empty"));
        }
        if arg.contains('\0') {
            return Err(invalid("an extra argument cannot contain NUL"));
        }
        if arg.chars().count() > LaunchOptions::MAX_ARG_CHARS {
            return Err(invalid(format!(
                "an extra argument has at most {} characters",
                LaunchOptions::MAX_ARG_CHARS
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
