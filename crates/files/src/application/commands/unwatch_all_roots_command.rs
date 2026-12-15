/// Stop watching every root, whoever watched it (the app is exiting). Not exposed to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnwatchAllRootsCommand;
