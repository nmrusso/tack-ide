use serde::Serialize;

use crate::application::mappers::input_fields::InputFields;

/// One question of an `AskUserQuestion` request. Its answer is keyed by `question`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QuestionView {
    pub question: String,
    /// A short label (Claude's `header`), when given.
    pub header: Option<String>,
    /// Several options may be picked (answer them joined by `", "`).
    pub multi_select: bool,
    /// The options offered; the user may also answer in their own words.
    pub options: Vec<QuestionOptionView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QuestionOptionView {
    pub label: String,
    pub description: Option<String>,
}

impl QuestionView {
    /// The questions of an `AskUserQuestion` input (malformed entries skipped, and left unread).
    pub(crate) fn all_of(input: &mut InputFields<'_>) -> Vec<Self> {
        input.items("questions", |question| {
            Some(Self {
                question: question.text("question")?,
                header: question.text("header"),
                multi_select: question.flag("multiSelect").unwrap_or(false),
                options: question.items("options", |option| {
                    Some(QuestionOptionView {
                        label: option.text("label")?,
                        description: option.text("description"),
                    })
                }),
            })
        })
    }
}
