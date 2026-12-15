//! The only LSP messages the bridge writes itself: the polite stop (`shutdown`, then `exit`)
//! sent before a server's process is ended.

/// Uses its own request id (`tack-shutdown`); the editor never sees the response.
pub const SHUTDOWN_REQUEST: &str = r#"{"jsonrpc":"2.0","id":"tack-shutdown","method":"shutdown"}"#;
pub const EXIT_NOTIFICATION: &str = r#"{"jsonrpc":"2.0","method":"exit"}"#;
