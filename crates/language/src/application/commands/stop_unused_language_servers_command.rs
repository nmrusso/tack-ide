/// Stop every server that has had no open document for the grace period (run periodically by
/// a job). Not exposed to the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StopUnusedLanguageServersCommand;
