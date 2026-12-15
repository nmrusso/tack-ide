use serde::{Deserialize, Serialize};

use crate::domain::model::setting_text::setting_text;
use crate::domain::types::settings_error::SettingsError;

/// How to run the language server of one language: a program (name on `PATH` or absolute
/// path) and its arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServerCommand {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

impl LanguageServerCommand {
    const MAX_TEXT: usize = 4_096;
    const MAX_ARGS: usize = 64;

    /// Checked: a command, at most 64 arguments, no control characters (`field` names it in
    /// errors).
    pub fn new(field: &str, command: &str, args: &[String]) -> Result<Self, SettingsError> {
        let command = setting_text(field, command, Self::MAX_TEXT)?;
        if args.len() > Self::MAX_ARGS {
            return Err(SettingsError::invalid_input(
                field,
                format!("at most {} arguments", Self::MAX_ARGS),
            ));
        }
        let args = args
            .iter()
            .map(|arg| setting_text(field, arg, Self::MAX_TEXT))
            .collect::<Result<_, _>>()?;
        Ok(Self { command, args })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_with_its_arguments() {
        let command =
            LanguageServerCommand::new("f", " basedpyright-langserver ", &["--stdio".to_owned()])
                .expect("command");
        assert_eq!(command.command, "basedpyright-langserver");
        assert_eq!(command.args, ["--stdio"]);
    }

    #[test]
    fn empty_commands_args_and_control_characters_are_rejected() {
        assert!(LanguageServerCommand::new("f", "", &[]).is_err());
        assert!(LanguageServerCommand::new("f", "x", &[" ".to_owned()]).is_err());
        assert!(LanguageServerCommand::new("f", "x\0", &[]).is_err());
        assert!(LanguageServerCommand::new("f", "x", &vec!["a".to_owned(); 65]).is_err());
    }
}
