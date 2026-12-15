use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::domain::model::setting_text::setting_text;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::types::default_worktree_mode::DefaultWorktreeMode;
use crate::domain::types::settings_error::SettingsError;

/// App-wide behavior: the shell whose login environment sessions start from, the worktree mode
/// of new projects, how long an idle language server lives and when a subagent is flagged.
/// Stored under `general`, shape 1 (the UI language keeps its own key, `ui.language`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GeneralSettings {
    /// A shell program (path or name on `PATH`); `None`: the user's `$SHELL`.
    pub shell: Option<String>,
    pub default_worktree_mode: DefaultWorktreeMode,
    /// Seconds a language server lives after its last document closes.
    pub lsp_idle_grace_secs: u32,
    /// Seconds one tool may run before its subagent is flagged `stalled`.
    pub stall_tool_after_secs: u32,
    /// Seconds without any sign of life before an idle subagent is flagged `silent`.
    pub stall_silent_after_secs: u32,
    /// Seconds between the background samples of the app's total CPU and memory (the
    /// resource button's label); `0`: off (no label, sampling only while the popover is open).
    pub resource_total_refresh_secs: u32,
}

impl GeneralSettings {
    pub const DEFAULT_LSP_IDLE_GRACE_SECS: u32 = 30;
    pub const LSP_IDLE_GRACE_SECS: RangeInclusive<u32> = 5..=3_600;
    pub const DEFAULT_STALL_TOOL_AFTER_SECS: u32 = 5 * 60;
    pub const DEFAULT_STALL_SILENT_AFTER_SECS: u32 = 3 * 60;
    pub const STALL_SECS: RangeInclusive<u32> = 10..=86_400;
    pub const DEFAULT_RESOURCE_TOTAL_REFRESH_SECS: u32 = 30;
    /// When on: `0` is off.
    pub const RESOURCE_TOTAL_REFRESH_SECS: RangeInclusive<u32> = 5..=3_600;
    const MAX_SHELL: usize = 4_096;
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            shell: None,
            default_worktree_mode: DefaultWorktreeMode::default(),
            lsp_idle_grace_secs: Self::DEFAULT_LSP_IDLE_GRACE_SECS,
            stall_tool_after_secs: Self::DEFAULT_STALL_TOOL_AFTER_SECS,
            stall_silent_after_secs: Self::DEFAULT_STALL_SILENT_AFTER_SECS,
            resource_total_refresh_secs: Self::DEFAULT_RESOURCE_TOTAL_REFRESH_SECS,
        }
    }
}

fn within(field: &str, value: u32, range: &RangeInclusive<u32>) -> Result<(), SettingsError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(SettingsError::invalid_input(
            field,
            format!(
                "must be between {} and {} seconds",
                range.start(),
                range.end()
            ),
        ))
    }
}

impl StoredSection for GeneralSettings {
    const KEY: &'static str = "general";

    fn validated(mut self) -> Result<Self, SettingsError> {
        self.shell = self
            .shell
            .map(|shell| setting_text("general.shell", &shell, Self::MAX_SHELL))
            .transpose()?;
        within(
            "general.lspIdleGraceSecs",
            self.lsp_idle_grace_secs,
            &Self::LSP_IDLE_GRACE_SECS,
        )?;
        within(
            "general.stallToolAfterSecs",
            self.stall_tool_after_secs,
            &Self::STALL_SECS,
        )?;
        within(
            "general.stallSilentAfterSecs",
            self.stall_silent_after_secs,
            &Self::STALL_SECS,
        )?;
        if self.resource_total_refresh_secs != 0 {
            within(
                "general.resourceTotalRefreshSecs",
                self.resource_total_refresh_secs,
                &Self::RESOURCE_TOTAL_REFRESH_SECS,
            )?;
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn defaults_follow_the_user_shell_and_the_documented_values() {
        let general = GeneralSettings::default();
        assert_eq!(general.shell, None);
        assert_eq!(general.default_worktree_mode, DefaultWorktreeMode::Off);
        assert_eq!(general.lsp_idle_grace_secs, 30);
        assert_eq!(general.stall_tool_after_secs, 300);
        assert_eq!(general.stall_silent_after_secs, 180);
        assert_eq!(general.resource_total_refresh_secs, 30);
        assert_eq!(general.clone().validated(), Ok(general));
    }

    #[test]
    fn a_shell_is_trimmed_and_cannot_hold_control_characters() {
        let with_shell = |shell: &str| GeneralSettings {
            shell: Some(shell.to_owned()),
            ..GeneralSettings::default()
        };
        assert_eq!(
            with_shell(" /usr/bin/zsh ").validated().map(|g| g.shell),
            Ok(Some("/usr/bin/zsh".to_owned()))
        );
        assert!(with_shell("").validated().is_err());
        assert!(with_shell("zsh\n-c evil").validated().is_err());
    }

    #[test]
    fn grace_and_thresholds_have_ranges() {
        let grace = |secs| GeneralSettings {
            lsp_idle_grace_secs: secs,
            ..GeneralSettings::default()
        };
        assert!(grace(4).validated().is_err());
        assert!(grace(5).validated().is_ok());
        assert!(grace(3_601).validated().is_err());
        let tool = GeneralSettings {
            stall_tool_after_secs: 9,
            ..GeneralSettings::default()
        };
        assert!(matches!(
            tool.validated(),
            Err(SettingsError::InvalidInput { field, .. }) if field == "general.stallToolAfterSecs"
        ));
        let silent = GeneralSettings {
            stall_silent_after_secs: 86_401,
            ..GeneralSettings::default()
        };
        assert!(silent.validated().is_err());
    }

    #[test]
    fn the_resource_total_refresh_is_off_or_within_its_range() {
        let refresh = |secs| GeneralSettings {
            resource_total_refresh_secs: secs,
            ..GeneralSettings::default()
        };
        assert!(refresh(0).validated().is_ok(), "off");
        assert!(refresh(4).validated().is_err());
        assert!(refresh(5).validated().is_ok());
        assert!(refresh(3_600).validated().is_ok());
        assert!(matches!(
            refresh(3_601).validated(),
            Err(SettingsError::InvalidInput { field, .. }) if field == "general.resourceTotalRefreshSecs"
        ));
    }

    #[test]
    fn a_value_saved_before_the_resource_refresh_existed_gets_its_default() {
        let stored = json!({ "lspIdleGraceSecs": 60 });
        let general = GeneralSettings::from_value(stored).expect("read");
        assert_eq!(general.lsp_idle_grace_secs, 60);
        assert_eq!(general.resource_total_refresh_secs, 30);
    }

    #[test]
    fn it_is_stored_camel_case_at_shape_one() {
        let general = GeneralSettings {
            default_worktree_mode: DefaultWorktreeMode::Ask,
            ..GeneralSettings::default()
        };
        let value = general.to_value();
        assert_eq!(value["defaultWorktreeMode"], json!("ask"));
        assert_eq!(value["lspIdleGraceSecs"], json!(30));
        assert_eq!(GeneralSettings::from_value(value), Ok(general));
        assert_eq!(GeneralSettings::definition().schema_version(), 1);
    }
}
