//! The JSON envelope of a hook frame → `ActivityReported`:
//!
//! ```json
//! {"v": 1, "provider": "claude", "session_id": "<TACK_SESSION_ID>",
//!  "fired": {"at_ms": 1765000000000, "seq": 1234}, "payload": {…}}
//! ```
//!
//! `fired` (when the hook fired) is optional and read tolerantly: absent or malformed, the
//! report has no stamp (it is ordered by arrival) rather than being dropped.
//!
//! `provider` is `claude` (the payload is a hook's stdin) or `codex` (the payload is the JSON
//! Codex passes to its `notify` program).
//!
//! `request_id` (optional): the hook waits on its connection for the app's decision. Only a
//! Claude `PermissionRequest` with a valid id (`HookRequestId`) is awaited
//! (`ClaudePermissionRequest::awaiting`); on any other frame it is ignored.
//!
//! Routing: the activity belongs to `session_id`, the app session whose terminal started the
//! CLI. Frames without a valid one, of another version or of an unknown provider are dropped
//! (the error is the reason, for the log).

use serde::Deserialize;
use serde_json::Value;
use shared::Timestamp;

use crate::domain::events::activity_reported::ActivityReported;
use crate::domain::types::claude_hook::ClaudeHook;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::hook_stamp::HookStamp;
use crate::domain::types::provider_activity::ProviderActivity;
use crate::infrastructure::mappers::claude_hook_mapper;
use crate::infrastructure::mappers::codex_notify_mapper;
use crate::infrastructure::mappers::hook_frame_error::HookFrameError;
use shared::SessionId;

#[derive(Deserialize)]
struct HookEnvelope {
    v: u64,
    provider: String,
    session_id: Option<String>,
    #[serde(default)]
    fired: Option<Value>,
    #[serde(default)]
    request_id: Option<Value>,
    payload: Value,
}

pub(crate) const VERSION: u64 = 1;

pub(crate) fn to_activity(body: &[u8], at: Timestamp) -> Result<ActivityReported, HookFrameError> {
    let envelope: HookEnvelope =
        serde_json::from_slice(body).map_err(HookFrameError::NotAnEnvelope)?;
    if envelope.v != VERSION {
        return Err(HookFrameError::UnsupportedVersion(envelope.v));
    }
    let session = envelope.session_id.ok_or(HookFrameError::NoSessionId)?;
    let session_id = SessionId::parse(&session).map_err(HookFrameError::InvalidSessionId)?;
    let activity = match envelope.provider.as_str() {
        "claude" => {
            let mut event = claude_hook_mapper::from_payload(&envelope.payload)?;
            if let ClaudeHook::PermissionRequest(request) = &mut event.hook {
                request.awaiting = envelope
                    .request_id
                    .as_ref()
                    .and_then(Value::as_str)
                    .and_then(HookRequestId::parse);
            }
            ProviderActivity::Claude(event)
        }
        "codex" => ProviderActivity::Codex(codex_notify_mapper::from_payload(&envelope.payload)?),
        other => return Err(HookFrameError::UnknownProvider(other.to_owned())),
    };
    Ok(ActivityReported {
        session_id,
        at,
        fired: envelope.fired.as_ref().and_then(stamp),
        activity,
    })
}

fn stamp(fired: &Value) -> Option<HookStamp> {
    let at_ms = i64::try_from(fired.get("at_ms")?.as_u64()?).ok()?;
    let seq = fired
        .get("seq")
        .and_then(Value::as_u64)
        .and_then(|seq| u32::try_from(seq).ok())
        .unwrap_or(0);
    Some(HookStamp {
        fired_at: Timestamp::from_millis(at_ms),
        seq,
    })
}
