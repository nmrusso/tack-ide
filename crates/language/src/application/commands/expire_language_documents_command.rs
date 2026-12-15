/// The editor (re)loaded: every open document is dropped after the grace period unless the
/// editor opens it again. Not exposed to the UI (the composition root runs it on page load).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExpireLanguageDocumentsCommand;
