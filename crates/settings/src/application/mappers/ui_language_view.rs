use serde::{Deserialize, Serialize};

use crate::domain::types::ui_language::UiLanguage;

/// The UI language setting for the UI: `"system"` (follow the OS locale), `"en"` or `"es"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum UiLanguageView {
    System,
    En,
    Es,
}

impl From<UiLanguage> for UiLanguageView {
    fn from(language: UiLanguage) -> Self {
        match language {
            UiLanguage::System => Self::System,
            UiLanguage::En => Self::En,
            UiLanguage::Es => Self::Es,
        }
    }
}

impl From<UiLanguageView> for UiLanguage {
    fn from(language: UiLanguageView) -> Self {
        match language {
            UiLanguageView::System => Self::System,
            UiLanguageView::En => Self::En,
            UiLanguageView::Es => Self::Es,
        }
    }
}
