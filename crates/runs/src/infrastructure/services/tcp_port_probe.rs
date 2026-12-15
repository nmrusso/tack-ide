use std::io::ErrorKind;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener};

use crate::application::ports::port_probe::PortProbe;

/// `PortProbe` by binding: a port is free when both wildcard addresses (IPv4 and IPv6) can be
/// bound on it (a listener on any local address conflicts with them). A system without IPv6
/// is judged on IPv4 alone.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct TcpPortProbe;

impl PortProbe for TcpPortProbe {
    fn is_free(&self, port: u16) -> bool {
        let v4 = TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)));
        if v4.is_err() {
            return false;
        }
        drop(v4);
        match TcpListener::bind(SocketAddr::from((Ipv6Addr::UNSPECIFIED, port))) {
            Ok(_) => true,
            Err(error) => error.kind() != ErrorKind::AddrInUse,
        }
    }

    fn any_free(&self) -> Option<u16> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).ok()?;
        listener.local_addr().ok().map(|address| address.port())
    }
}
