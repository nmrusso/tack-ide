// Offender: no `use`, but a fully qualified process spawn and a grouped, renamed std::fs import.
use std::{collections::HashMap, fs as filesystem};
// Offender: OS I/O (environment, sockets, the trash, raw syscalls) belongs behind a port.
use std::env;
use std::net::TcpStream;

pub struct Shell;

impl Shell {
    pub fn start(&self) {
        let _ = tokio::process::Command::new("sh");
        let _: HashMap<u8, u8> = HashMap::new();
        let _ = filesystem::read("x");
        let _ = env::var("SHELL");
        let _ = TcpStream::connect("127.0.0.1:1");
        let _ = trash::delete("x");
        let _ = nix::unistd::getpid();
    }
}
