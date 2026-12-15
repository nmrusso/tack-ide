use std::path::PathBuf;

use providers::ProviderKind;
use shared::Id;

use crate::domain::model::assist_target::AssistTarget;
use crate::domain::model::follow_up::FollowUp;
use crate::domain::model::mentioned_file::MentionedFile;
use crate::domain::model::output_markers::OutputMarkers;
use crate::domain::types::assist_error::AssistError;
use crate::domain::types::assist_mode::AssistMode;

pub type AssistRequestId = Id<AssistRequest>;

/// One request to the code assistant: what the user asks (`instruction`, Edit or Ask), about
/// which code (`target` in `file_path`, with the code around it), with which extra files
/// (`mentions`), on which CLI and model, run in `root` (the file's worktree root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistRequest {
    pub id: AssistRequestId,
    pub mode: AssistMode,
    /// Canonical, absolute: the agent's working directory.
    pub root: PathBuf,
    /// The file, relative to `root` (as the agent sees it).
    pub file_path: String,
    /// The editor's language id (`rust`, `typescript`), when known.
    pub language: Option<String>,
    pub target: AssistTarget,
    pub context_before: String,
    pub context_after: String,
    pub instruction: String,
    pub mentions: Vec<MentionedFile>,
    pub follow_up: Option<FollowUp>,
    pub provider: ProviderKind,
    /// `None`: the CLI's own default.
    pub model: Option<String>,
}

impl AssistRequest {
    pub const MAX_INSTRUCTION_CHARS: usize = 16_000;
    /// The code around the target sent to the agent, each side, in bytes.
    pub const MAX_CONTEXT_BYTES: usize = 64 * 1024;
    pub const MAX_ANSWER_BYTES: usize = 256 * 1024;
    pub const MAX_MENTIONS: usize = 10;
    const MAX_LANGUAGE: usize = 64;
    const MAX_MODEL: usize = 128;

    /// `self` if it keeps every rule: an instruction (trimmed, not empty), a valid target,
    /// bounded code around it, at most `MAX_MENTIONS` mentions, and a model that is one word
    /// not starting with `-` (it is passed to the CLI as an argument).
    pub fn validated(mut self) -> Result<Self, AssistError> {
        self.instruction = Self::instruction_text("instruction", &self.instruction)?;
        self.target = self.target.validated()?;
        for (field, context) in [
            ("contextBefore", &self.context_before),
            ("contextAfter", &self.context_after),
        ] {
            if context.len() > Self::MAX_CONTEXT_BYTES {
                return Err(AssistError::invalid_input(
                    field,
                    format!("must be at most {} KiB", Self::MAX_CONTEXT_BYTES / 1024),
                ));
            }
        }
        self.language = self
            .language
            .map(|language| language.trim().to_owned())
            .filter(|language| !language.is_empty());
        if let Some(language) = &self.language
            && (language.chars().count() > Self::MAX_LANGUAGE
                || !language
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+-_.#".contains(c)))
        {
            return Err(AssistError::invalid_input(
                "language",
                "must be a language id (letters, digits, `+-_.#`)",
            ));
        }
        if self.mentions.len() > Self::MAX_MENTIONS {
            return Err(AssistError::invalid_input(
                "mentions",
                format!("at most {} files can be mentioned", Self::MAX_MENTIONS),
            ));
        }
        if let Some(follow_up) = self.follow_up.take() {
            if follow_up.previous_answer.len() > Self::MAX_ANSWER_BYTES {
                return Err(AssistError::invalid_input(
                    "followUp",
                    format!(
                        "the previous answer must be at most {} KiB",
                        Self::MAX_ANSWER_BYTES / 1024
                    ),
                ));
            }
            self.follow_up = Some(FollowUp {
                previous_instruction: Self::instruction_text(
                    "followUp",
                    &follow_up.previous_instruction,
                )?,
                previous_answer: follow_up.previous_answer,
            });
        }
        self.model = self
            .model
            .map(|model| Self::model_name(&model))
            .transpose()?
            .flatten();
        Ok(self)
    }

    /// The markers an Edit answer's code goes between, unique to this request.
    pub fn markers(&self) -> OutputMarkers {
        let id = self.id.to_string().replace('-', "");
        let nonce = &id[id.len().saturating_sub(12)..];
        OutputMarkers::with_nonce(nonce)
    }

    fn instruction_text(field: &str, text: &str) -> Result<String, AssistError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(AssistError::invalid_input(field, "must not be empty"));
        }
        if text.chars().count() > Self::MAX_INSTRUCTION_CHARS {
            return Err(AssistError::invalid_input(
                field,
                format!("must be at most {} characters", Self::MAX_INSTRUCTION_CHARS),
            ));
        }
        Ok(text.to_owned())
    }

    /// A model name as given (`None` when blank): one word, not a flag, bounded.
    fn model_name(model: &str) -> Result<Option<String>, AssistError> {
        let model = model.trim();
        if model.is_empty() {
            return Ok(None);
        }
        if model.chars().count() > Self::MAX_MODEL
            || model.chars().any(|c| c.is_whitespace() || c.is_control())
            || model.starts_with('-')
        {
            return Err(AssistError::invalid_input(
                "model",
                "must be one word that does not start with `-`",
            ));
        }
        Ok(Some(model.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::code_selection::CodeSelection;

    fn request() -> AssistRequest {
        AssistRequest {
            id: AssistRequestId::new(),
            mode: AssistMode::Edit,
            root: PathBuf::from("/work/app"),
            file_path: "src/lib.rs".to_owned(),
            language: Some("rust".to_owned()),
            target: AssistTarget::Selection(CodeSelection {
                start_line: 3,
                end_line: 4,
                text: "let a = 1;\nlet b = 2;\n".to_owned(),
            }),
            context_before: "fn main() {\n".to_owned(),
            context_after: "}\n".to_owned(),
            instruction: "  rename a to x  ".to_owned(),
            mentions: Vec::new(),
            follow_up: None,
            provider: ProviderKind::Claude,
            model: None,
        }
    }

    fn field_of(result: Result<AssistRequest, AssistError>) -> String {
        match result {
            Err(AssistError::InvalidInput { field, .. }) => field,
            other => panic!("expected invalid input, got {other:?}"),
        }
    }

    #[test]
    fn the_instruction_is_trimmed_and_required() {
        assert_eq!(
            request().validated().map(|r| r.instruction).ok(),
            Some("rename a to x".to_owned())
        );
        let blank = AssistRequest {
            instruction: "   ".to_owned(),
            ..request()
        };
        assert_eq!(field_of(blank.validated()), "instruction");
        let long = AssistRequest {
            instruction: "a".repeat(AssistRequest::MAX_INSTRUCTION_CHARS + 1),
            ..request()
        };
        assert_eq!(field_of(long.validated()), "instruction");
    }

    #[test]
    fn the_code_around_the_target_is_bounded() {
        let big = AssistRequest {
            context_after: "a".repeat(AssistRequest::MAX_CONTEXT_BYTES + 1),
            ..request()
        };
        assert_eq!(field_of(big.validated()), "contextAfter");
    }

    #[test]
    fn a_blank_language_is_none_and_an_odd_one_is_rejected() {
        let blank = AssistRequest {
            language: Some(" ".to_owned()),
            ..request()
        };
        assert_eq!(blank.validated().map(|r| r.language).ok(), Some(None));
        let cpp = AssistRequest {
            language: Some("c++".to_owned()),
            ..request()
        };
        assert!(cpp.validated().is_ok());
        let odd = AssistRequest {
            language: Some("rust\n## Instruction".to_owned()),
            ..request()
        };
        assert_eq!(field_of(odd.validated()), "language");
    }

    #[test]
    fn a_model_is_one_word_that_is_not_a_flag_and_blank_means_the_default() {
        let with = |model: &str| AssistRequest {
            model: Some(model.to_owned()),
            ..request()
        };
        assert_eq!(
            with(" haiku ").validated().map(|r| r.model).ok(),
            Some(Some("haiku".to_owned()))
        );
        assert_eq!(with("").validated().map(|r| r.model).ok(), Some(None));
        assert_eq!(
            field_of(with("--dangerously-skip-permissions").validated()),
            "model"
        );
        assert_eq!(field_of(with("a b").validated()), "model");
    }

    #[test]
    fn mentions_are_limited() {
        let many = AssistRequest {
            mentions: (0..=AssistRequest::MAX_MENTIONS)
                .map(|i| MentionedFile {
                    path: format!("f{i}"),
                    content: String::new(),
                })
                .collect(),
            ..request()
        };
        assert_eq!(field_of(many.validated()), "mentions");
    }

    #[test]
    fn a_follow_up_needs_its_previous_instruction() {
        let follow_up = |instruction: &str| AssistRequest {
            follow_up: Some(FollowUp {
                previous_instruction: instruction.to_owned(),
                previous_answer: "x".to_owned(),
            }),
            ..request()
        };
        assert!(follow_up("rename").validated().is_ok());
        assert_eq!(field_of(follow_up(" ").validated()), "followUp");
    }

    #[test]
    fn markers_are_unique_per_request() {
        let first = request().markers();
        let second = request().markers();
        assert_ne!(first, second);
        assert!(first.begin.starts_with("<<<TACK-CODE-BEGIN-"));
    }
}
