use shared::Timestamp;

/// A timestamp as JavaScript milliseconds since the epoch (a `number`, not a `bigint`).
pub(crate) fn millis(at: Timestamp) -> f64 {
    // Milliseconds since 1970 stay far below 2^53: exact as `f64`.
    at.as_millis() as f64
}
