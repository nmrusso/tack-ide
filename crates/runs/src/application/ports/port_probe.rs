/// Port: which TCP ports of this computer are free.
pub trait PortProbe: Send + Sync {
    /// Nothing listens on `port` (any local address).
    fn is_free(&self, port: u16) -> bool;

    /// Any port the system says is free now.
    fn any_free(&self) -> Option<u16>;
}
