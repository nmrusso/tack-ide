// Offender: an application service emitting to the UI directly.
pub fn notify() {
    crate::presentation::gateways::session_gateway::emit();
}
