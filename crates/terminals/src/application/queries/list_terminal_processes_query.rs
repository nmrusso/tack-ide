/// Every running terminal whose process the host can name, with its pid, for other modules
/// (Resources measures each one's process tree). Not exposed to the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListTerminalProcessesQuery {}
