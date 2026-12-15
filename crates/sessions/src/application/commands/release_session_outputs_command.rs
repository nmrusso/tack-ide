/// Release the output channels of every session (the UI that received them was reloaded).
/// Not exposed to the UI: the app runs it when the webview (re)loads a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseSessionOutputsCommand;
