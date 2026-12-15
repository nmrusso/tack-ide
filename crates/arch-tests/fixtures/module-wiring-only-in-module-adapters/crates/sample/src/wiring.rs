//! Allowed: wiring hands another module's handlers to the adapters.
use other::wiring::OtherHandlers;

pub fn build(other: OtherHandlers) -> OtherHandlers {
    other
}
