//! What a waiting hook says on its connection before it ends because its wait ran out, one frame
//! (framed as its first one, see `hook_frame_reader`):
//!
//! ```json
//! {"v": 1, "request_id": "<id>", "wait_over": true}
//! ```
//!
//! A hook that is killed cannot say it, and an older `tack-hook` does not: anything else, nothing
//! included, is a wait that was cut.

use serde_json::{Value, json};

use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::hook_wait_end::HookWaitEnd;
use crate::infrastructure::mappers::hook_reply_mapper::VERSION;

/// Far more than the frame takes.
pub(crate) const MAX_BYTES: u64 = 1024;

/// How the wait on `request` ended, from all its hook `said` after its request.
pub(crate) fn to_wait_end(said: &[u8], request: &HookRequestId) -> HookWaitEnd {
    let farewell = json!({ "v": VERSION, "request_id": request.as_str(), "wait_over": true });
    let body = said
        .split_first_chunk::<4>()
        .filter(|(length, body)| usize::try_from(u32::from_be_bytes(**length)) == Ok(body.len()))
        .and_then(|(_, body)| serde_json::from_slice::<Value>(body).ok());
    if body == Some(farewell) {
        HookWaitEnd::RanOut
    } else {
        HookWaitEnd::Cut
    }
}
