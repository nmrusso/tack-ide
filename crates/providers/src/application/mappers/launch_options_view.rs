use serde::{Deserialize, Serialize};

use crate::domain::model::launch_options::{
    ClaudeEffort, ClaudeLaunchOptions, ClaudePermissionMode, CodexApproval, CodexLaunchOptions,
    CodexSandbox, LaunchOptions,
};
use crate::domain::types::provider_error::ProviderError;

/// Claude's permission mode: `"default"` passes no `--permission-mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ClaudePermissionModeView {
    Default,
    AcceptEdits,
    Plan,
    Auto,
    DontAsk,
    BypassPermissions,
}

/// Claude's `--effort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ClaudeEffortView {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

/// Codex's `-s`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "kebab-case")]
pub enum CodexSandboxView {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

/// Codex's `-a`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "kebab-case")]
pub enum CodexApprovalView {
    OnRequest,
    Never,
}

/// The CLI options a session is launched with, as the UI sends and shows them (tagged by
/// `provider`). Absent optional fields mean "not passed"; `extraArgs` go to the CLI as separate
/// arguments, never through a shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(
    tag = "provider",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LaunchOptionsView {
    Claude {
        permission_mode: ClaudePermissionModeView,
        #[serde(default)]
        #[specta(optional)]
        model: Option<String>,
        #[serde(default)]
        #[specta(optional)]
        effort: Option<ClaudeEffortView>,
        #[serde(default)]
        extra_args: Vec<String>,
    },
    Codex {
        #[serde(default)]
        #[specta(optional)]
        sandbox: Option<CodexSandboxView>,
        #[serde(default)]
        #[specta(optional)]
        approval: Option<CodexApprovalView>,
        #[serde(default)]
        #[specta(optional)]
        model: Option<String>,
        /// `--dangerously-bypass-approvals-and-sandbox` (sandbox and approval are then not
        /// passed).
        #[serde(default)]
        bypass_approvals_and_sandbox: bool,
        #[serde(default)]
        extra_args: Vec<String>,
    },
}

impl From<&LaunchOptions> for LaunchOptionsView {
    fn from(options: &LaunchOptions) -> Self {
        match options {
            LaunchOptions::Claude(options) => Self::Claude {
                permission_mode: options.permission_mode.into(),
                model: options.model.clone(),
                effort: options.effort.map(Into::into),
                extra_args: options.extra_args.clone(),
            },
            LaunchOptions::Codex(options) => Self::Codex {
                sandbox: options.sandbox.map(Into::into),
                approval: options.approval.map(Into::into),
                model: options.model.clone(),
                bypass_approvals_and_sandbox: options.bypass_approvals_and_sandbox,
                extra_args: options.extra_args.clone(),
            },
        }
    }
}

impl TryFrom<LaunchOptionsView> for LaunchOptions {
    type Error = ProviderError;

    /// Validated (`LaunchOptions::validated`).
    fn try_from(view: LaunchOptionsView) -> Result<Self, Self::Error> {
        let options = match view {
            LaunchOptionsView::Claude {
                permission_mode,
                model,
                effort,
                extra_args,
            } => Self::Claude(ClaudeLaunchOptions {
                permission_mode: permission_mode.into(),
                model,
                effort: effort.map(Into::into),
                extra_args,
            }),
            LaunchOptionsView::Codex {
                sandbox,
                approval,
                model,
                bypass_approvals_and_sandbox,
                extra_args,
            } => Self::Codex(CodexLaunchOptions {
                sandbox: sandbox.map(Into::into),
                approval: approval.map(Into::into),
                model,
                bypass_approvals_and_sandbox,
                extra_args,
            }),
        };
        options.validated()
    }
}

/// Two-way conversions between a domain enum and its view (same variants).
macro_rules! mirror {
    ($domain:ident, $view:ident, [$($variant:ident),+]) => {
        impl From<$domain> for $view {
            fn from(value: $domain) -> Self {
                match value {
                    $($domain::$variant => Self::$variant,)+
                }
            }
        }

        impl From<$view> for $domain {
            fn from(value: $view) -> Self {
                match value {
                    $($view::$variant => Self::$variant,)+
                }
            }
        }
    };
}

mirror!(
    ClaudePermissionMode,
    ClaudePermissionModeView,
    [Default, AcceptEdits, Plan, Auto, DontAsk, BypassPermissions]
);
mirror!(
    ClaudeEffort,
    ClaudeEffortView,
    [Low, Medium, High, Xhigh, Max]
);
mirror!(
    CodexSandbox,
    CodexSandboxView,
    [ReadOnly, WorkspaceWrite, DangerFullAccess]
);
mirror!(CodexApproval, CodexApprovalView, [OnRequest, Never]);
