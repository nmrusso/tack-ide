//! The app's reply to a waiting hook, as the JSON body of one frame (same framing as the hook's,
//! see `hook_frame_reader`):
//!
//! ```json
//! {"v": 1, "request_id": "<id>", "decision": {…} | null}
//! ```
//!
//! `decision` is what Claude reads as `hookSpecificOutput.decision` of a `PermissionRequest`
//! hook (`tack-hook` wraps it): `{"behavior": "allow", "updatedInput"?: {…},
//! "updatedPermissions"?: […]}` or `{"behavior": "deny", "message": "…", "interrupt": false}`;
//! `null` releases the hook without a decision (the CLI's own prompt answers).

use serde_json::{Map, Value, json};

use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::permission_decision::PermissionDecision;

pub(crate) const VERSION: u64 = 1;

pub(crate) fn to_body(request: &HookRequestId, decision: Option<&PermissionDecision>) -> Vec<u8> {
    json!({
        "v": VERSION,
        "request_id": request.as_str(),
        "decision": decision.map(decision_json),
    })
    .to_string()
    .into_bytes()
}

fn decision_json(decision: &PermissionDecision) -> Value {
    match decision {
        PermissionDecision::Allow {
            updated_input,
            updated_permissions,
        } => {
            let mut fields = Map::new();
            fields.insert("behavior".to_owned(), json!("allow"));
            if let Some(input) = updated_input {
                fields.insert("updatedInput".to_owned(), input.clone());
            }
            if !updated_permissions.is_empty() {
                fields.insert(
                    "updatedPermissions".to_owned(),
                    Value::Array(updated_permissions.clone()),
                );
            }
            Value::Object(fields)
        }
        PermissionDecision::Deny { message, interrupt } => json!({
            "behavior": "deny",
            "message": message,
            "interrupt": interrupt,
        }),
    }
}
