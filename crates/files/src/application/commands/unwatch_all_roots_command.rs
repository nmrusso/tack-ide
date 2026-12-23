/// Stop watching every root the page watched, however many of its views did (it reloaded, or the
/// app is exiting). Not exposed to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnwatchAllRootsCommand;
