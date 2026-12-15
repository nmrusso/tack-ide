use providers::{
    ClaudeEffort, ClaudeLaunchOptions, ClaudePermissionMode, CodexApproval, CodexLaunchOptions,
    CodexSandbox, LaunchOptions, ProviderKind,
};
use serde::{Deserialize, Serialize};

use crate::infrastructure::mappers::session_row_error::SessionRowError;

/// The record version this app writes. Rows of older builds have none (read as 0): they hold
/// the same fields, written from the Provider module's view of the options.
const VERSION: u32 = 1;

/// A session's (or a set entry's) launch options as stored, owned by this module's storage so
/// that a change of the UI's view of the options never resets what was saved:
/// `{"version":1,"provider":"claude","permissionMode":"plan","model":null,"effort":"high","extraArgs":[]}`
/// or `{"version":1,"provider":"codex","sandbox":"read-only","approval":"never","model":null,"bypassApprovalsAndSandbox":false,"extraArgs":[]}`.
/// Older builds read it too (they ignore `version`).
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct LaunchOptionsRecord {
    #[serde(default)]
    version: u32,
    #[serde(flatten)]
    options: OptionsRecord,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(
    tag = "provider",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum OptionsRecord {
    Claude {
        permission_mode: PermissionModeRecord,
        #[serde(default)]
        model: Option<String>,
        #[serde(default)]
        effort: Option<EffortRecord>,
        #[serde(default)]
        extra_args: Vec<String>,
    },
    Codex {
        #[serde(default)]
        sandbox: Option<SandboxRecord>,
        #[serde(default)]
        approval: Option<ApprovalRecord>,
        #[serde(default)]
        model: Option<String>,
        #[serde(default)]
        bypass_approvals_and_sandbox: bool,
        #[serde(default)]
        extra_args: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum PermissionModeRecord {
    Default,
    AcceptEdits,
    Plan,
    Auto,
    DontAsk,
    BypassPermissions,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum EffortRecord {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SandboxRecord {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ApprovalRecord {
    OnRequest,
    Never,
}

impl LaunchOptionsRecord {
    pub(crate) fn of(options: &LaunchOptions) -> Self {
        let options = match options {
            LaunchOptions::Claude(options) => OptionsRecord::Claude {
                permission_mode: options.permission_mode.into(),
                model: options.model.clone(),
                effort: options.effort.map(Into::into),
                extra_args: options.extra_args.clone(),
            },
            LaunchOptions::Codex(options) => OptionsRecord::Codex {
                sandbox: options.sandbox.map(Into::into),
                approval: options.approval.map(Into::into),
                model: options.model.clone(),
                bypass_approvals_and_sandbox: options.bypass_approvals_and_sandbox,
                extra_args: options.extra_args.clone(),
            },
        };
        Self {
            version: VERSION,
            options,
        }
    }

    /// As stored. Cannot fail: plain strings, booleans and unit variants.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The options it holds for a `provider` session (validated like the user's).
    pub(crate) fn into_options(
        self,
        provider: ProviderKind,
    ) -> Result<LaunchOptions, SessionRowError> {
        if self.version > VERSION {
            return Err(SessionRowError::NewerLaunchOptions {
                found: self.version,
                supported: VERSION,
            });
        }
        let options = match self.options {
            OptionsRecord::Claude {
                permission_mode,
                model,
                effort,
                extra_args,
            } => LaunchOptions::Claude(ClaudeLaunchOptions {
                permission_mode: permission_mode.into(),
                model,
                effort: effort.map(Into::into),
                extra_args,
            }),
            OptionsRecord::Codex {
                sandbox,
                approval,
                model,
                bypass_approvals_and_sandbox,
                extra_args,
            } => LaunchOptions::Codex(CodexLaunchOptions {
                sandbox: sandbox.map(Into::into),
                approval: approval.map(Into::into),
                model,
                bypass_approvals_and_sandbox,
                extra_args,
            }),
        };
        if options.provider() != provider {
            return Err(SessionRowError::LaunchOptionsOfAnotherProvider {
                found: options.provider(),
                expected: provider,
            });
        }
        options
            .validated()
            .map_err(SessionRowError::InvalidLaunchOptions)
    }
}

/// The saved options of a `provider` session: `saved` read as a record. Its provider's defaults
/// when none were saved (a row of a build before launch options) or, with a warning, when they
/// can no longer be used.
pub(crate) fn saved_launch_options(
    saved: Option<Result<LaunchOptionsRecord, serde_json::Error>>,
    provider: ProviderKind,
) -> LaunchOptions {
    let Some(saved) = saved else {
        return LaunchOptions::default_for(provider);
    };
    match saved
        .map_err(SessionRowError::LaunchOptions)
        .and_then(|record| record.into_options(provider))
    {
        Ok(options) => options,
        Err(reason) => {
            tracing::warn!(%provider, reason = %shared::error_chain(&reason), "saved launch options cannot be used: the provider's defaults instead");
            LaunchOptions::default_for(provider)
        }
    }
}

/// Two-way conversions between a Provider module enum and its record (same variants).
macro_rules! mirror {
    ($domain:ident, $record:ident, [$($variant:ident),+]) => {
        impl From<$domain> for $record {
            fn from(value: $domain) -> Self {
                match value {
                    $($domain::$variant => Self::$variant,)+
                }
            }
        }

        impl From<$record> for $domain {
            fn from(value: $record) -> Self {
                match value {
                    $($record::$variant => Self::$variant,)+
                }
            }
        }
    };
}

mirror!(
    ClaudePermissionMode,
    PermissionModeRecord,
    [Default, AcceptEdits, Plan, Auto, DontAsk, BypassPermissions]
);
mirror!(ClaudeEffort, EffortRecord, [Low, Medium, High, Xhigh, Max]);
mirror!(
    CodexSandbox,
    SandboxRecord,
    [ReadOnly, WorkspaceWrite, DangerFullAccess]
);
mirror!(CodexApproval, ApprovalRecord, [OnRequest, Never]);
