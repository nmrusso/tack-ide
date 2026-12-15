use serde::Deserialize;
use serde_json::{Value, json};

use crate::domain::types::client_message_route::ClientMessageRoute;

/// The LSP `initialize` handshake of one server, observed by the bridge (it reads only
/// `method`, `id` and the `initialize` result; everything else passes through untouched).
///
/// A server accepts `initialize` once. When the editor connects again to a server that is
/// already initialized (the webview reloaded), its `initialize` is answered here with the
/// server's original result and the `initialized` that follows is not passed on, so the server
/// never sees a second handshake.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Handshake {
    state: State,
    swallow_initialized: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
enum State {
    #[default]
    NotStarted,
    /// The editor sent `initialize` with this id; the server has not answered yet.
    Awaiting { request_id: Value },
    /// The server answered `initialize` with this result.
    Done { result: Value },
}

/// The fields of a JSON-RPC message the handshake looks at.
#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    id: Option<Value>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    result: Option<Value>,
}

impl Envelope {
    fn parse(message: &str) -> Option<Self> {
        serde_json::from_str(message).ok()
    }

    fn is_initialize_request(&self) -> bool {
        self.id.is_some() && self.method.as_deref() == Some("initialize")
    }

    fn is_initialized_notification(&self) -> bool {
        self.id.is_none() && self.method.as_deref() == Some("initialized")
    }

    fn is_response_to(&self, request_id: &Value) -> bool {
        self.method.is_none() && self.id.as_ref() == Some(request_id)
    }
}

impl Handshake {
    /// What to do with a message the editor sends to the server.
    pub fn route_client_message(&mut self, message: &str) -> ClientMessageRoute {
        // Cheap pre-check: only `initialize` / `initialized` matter (both contain the word).
        if !message.contains("initialize") {
            return ClientMessageRoute::Forward;
        }
        let Some(envelope) = Envelope::parse(message) else {
            return ClientMessageRoute::Forward;
        };
        if envelope.is_initialize_request() {
            let request_id = envelope.id.unwrap_or(Value::Null);
            if let State::Done { result } = &self.state {
                self.swallow_initialized = true;
                let reply = json!({ "jsonrpc": "2.0", "id": request_id, "result": result });
                return ClientMessageRoute::Reply(reply.to_string());
            }
            self.state = State::Awaiting { request_id };
            return ClientMessageRoute::Forward;
        }
        if envelope.is_initialized_notification() && self.swallow_initialized {
            self.swallow_initialized = false;
            return ClientMessageRoute::Drop;
        }
        ClientMessageRoute::Forward
    }

    /// Looks at a message the server sends: the answer to `initialize` is remembered.
    pub fn observe_server_message(&mut self, message: &str) {
        let State::Awaiting { request_id } = &self.state else {
            return;
        };
        let Some(envelope) = Envelope::parse(message) else {
            return;
        };
        if !envelope.is_response_to(request_id) {
            return;
        }
        self.state = match envelope.result {
            Some(result) => State::Done { result },
            // An error answer: the editor may try again.
            None => State::NotStarted,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Handshake {
        fn is_initialized(&self) -> bool {
            matches!(self.state, State::Done { .. })
        }
    }

    const INITIALIZE_1: &str =
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"rootUri":null}}"#;
    const RESULT_1: &str =
        r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"hoverProvider":true}}}"#;
    const INITIALIZED: &str = r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#;

    fn initialized() -> Handshake {
        let mut handshake = Handshake::default();
        assert_eq!(
            handshake.route_client_message(INITIALIZE_1),
            ClientMessageRoute::Forward
        );
        handshake.observe_server_message(RESULT_1);
        assert_eq!(
            handshake.route_client_message(INITIALIZED),
            ClientMessageRoute::Forward
        );
        handshake
    }

    #[test]
    fn forwards_everything_of_the_first_handshake_and_remembers_its_result() {
        let handshake = initialized();
        assert!(handshake.is_initialized());
    }

    #[test]
    fn answers_a_second_initialize_with_the_first_result_and_its_own_id() {
        let mut handshake = initialized();

        let route =
            handshake.route_client_message(r#"{"jsonrpc":"2.0","id":"x-7","method":"initialize"}"#);

        let ClientMessageRoute::Reply(reply) = route else {
            panic!("expected a local reply, got {route:?}");
        };
        let reply: Value = serde_json::from_str(&reply).expect("json");
        assert_eq!(
            reply,
            json!({ "jsonrpc": "2.0", "id": "x-7", "result": { "capabilities": { "hoverProvider": true } } })
        );
        assert_eq!(
            handshake.route_client_message(INITIALIZED),
            ClientMessageRoute::Drop
        );
        // Only that one `initialized` is swallowed.
        assert_eq!(
            handshake.route_client_message(INITIALIZED),
            ClientMessageRoute::Forward
        );
    }

    #[test]
    fn other_messages_pass_through() {
        let mut handshake = initialized();
        let hover = r#"{"jsonrpc":"2.0","id":9,"method":"textDocument/hover","params":{}}"#;
        assert_eq!(
            handshake.route_client_message(hover),
            ClientMessageRoute::Forward
        );
        assert_eq!(
            handshake.route_client_message("not json, mentions initialize"),
            ClientMessageRoute::Forward
        );
    }

    #[test]
    fn ignores_server_messages_that_are_not_the_initialize_answer() {
        let mut handshake = Handshake::default();
        handshake.route_client_message(INITIALIZE_1);

        handshake.observe_server_message(
            r#"{"jsonrpc":"2.0","method":"window/logMessage","params":{}}"#,
        );
        handshake.observe_server_message(r#"{"jsonrpc":"2.0","id":2,"result":{}}"#);
        assert!(!handshake.is_initialized());

        handshake.observe_server_message(RESULT_1);
        assert!(handshake.is_initialized());
    }

    #[test]
    fn an_error_answer_lets_the_editor_initialize_again() {
        let mut handshake = Handshake::default();
        handshake.route_client_message(INITIALIZE_1);
        handshake.observe_server_message(
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32603,"message":"boom"}}"#,
        );
        assert!(!handshake.is_initialized());
        assert_eq!(
            handshake.route_client_message(INITIALIZE_1),
            ClientMessageRoute::Forward
        );
    }
}
