/// Stop every language server and wait until their processes are gone (the app is exiting).
/// Not exposed to the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StopAllLanguageServersCommand;
