/// What the user trusts, or which project decides it, changed: stop every server that runs workspace code in a folder that is
/// not trusted (any more).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopUntrustedLanguageServersCommand;
