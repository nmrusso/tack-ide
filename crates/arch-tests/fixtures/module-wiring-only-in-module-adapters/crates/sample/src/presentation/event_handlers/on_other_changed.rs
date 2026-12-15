//! Breaks the rule: a glob over another module's root reaches its `wiring`.
use other::*;

pub(crate) fn start(handlers: wiring::OtherHandlers) -> usize {
    handlers.count
}
