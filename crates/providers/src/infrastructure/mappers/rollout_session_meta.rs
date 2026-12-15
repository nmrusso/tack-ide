use std::path::PathBuf;

use serde_json::Value;
use shared::Timestamp;

use crate::infrastructure::mappers::civil_date::CivilDate;

/// The first line of a Codex rollout file (`rollout-*.jsonl`): which session it is, where it
/// runs and when it started.
///
/// Parsed tolerantly (TECHNICAL.md §6.1, external formats): the current shape is
/// `{"timestamp", "type": "session_meta", "payload": {"id", "timestamp", "cwd", …}}`; older
/// CLIs wrote the fields at the top level. Unknown fields are ignored; a line without an id, a
/// cwd or a readable timestamp is not a session start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RolloutSessionMeta {
    pub(crate) id: String,
    pub(crate) cwd: PathBuf,
    pub(crate) started_at: Timestamp,
}

impl RolloutSessionMeta {
    pub(crate) fn parse(first_line: &str) -> Option<Self> {
        let line: Value = serde_json::from_str(first_line.trim()).ok()?;
        let meta = match line.get("type").and_then(Value::as_str) {
            Some("session_meta") => line.get("payload")?,
            Some(_) => return None,
            None => &line,
        };
        let text = |field: &str| meta.get(field).and_then(Value::as_str);
        let id = text("id").map(str::trim).filter(|id| !id.is_empty())?;
        let cwd = text("cwd").filter(|cwd| !cwd.is_empty())?;
        let started_at = text("timestamp")
            .or_else(|| line.get("timestamp").and_then(Value::as_str))
            .and_then(parse_rfc3339)?;
        Some(Self {
            id: id.to_owned(),
            cwd: PathBuf::from(cwd),
            started_at,
        })
    }
}

/// `YYYY-MM-DDTHH:MM:SS[.fraction](Z|±HH:MM)` → milliseconds since the Unix epoch (UTC).
fn parse_rfc3339(text: &str) -> Option<Timestamp> {
    let text = text.trim();
    let (date, rest) = text.split_once(['T', 't', ' '])?;
    let mut date_parts = date.splitn(3, '-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;

    let offset_at = rest.find(['Z', 'z', '+', '-']).unwrap_or(rest.len());
    let (time, offset) = rest.split_at(offset_at);
    let offset_minutes = match offset {
        "" | "Z" | "z" => 0,
        signed => {
            let sign = if signed.starts_with('-') { -1 } else { 1 };
            let (hours, minutes) = signed.get(1..)?.split_once(':')?;
            sign * (hours.parse::<i64>().ok()? * 60 + minutes.parse::<i64>().ok()?)
        }
    };

    let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
    let mut clock_parts = clock.splitn(3, ':');
    let hours: i64 = clock_parts.next()?.parse().ok()?;
    let minutes: i64 = clock_parts.next()?.parse().ok()?;
    let seconds: i64 = clock_parts.next()?.parse().ok()?;
    if hours > 23 || minutes > 59 || seconds > 60 {
        return None;
    }
    let millis_of_fraction = if fraction.is_empty() {
        0
    } else {
        if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let first_three: String = fraction.chars().chain("00".chars()).take(3).collect();
        first_three.parse::<i64>().ok()?
    };

    let days = CivilDate { year, month, day }.to_unix_days()?;
    let seconds_of_day = hours * 3_600 + minutes * 60 + seconds - offset_minutes * 60;
    Some(Timestamp::from_millis(
        (days * 86_400 + seconds_of_day) * 1_000 + millis_of_fraction,
    ))
}
