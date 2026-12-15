//! A stateless concept: module-level functions and constants, no unit struct as a namespace.

pub const FIRST_PORT: u16 = 3000;

pub fn choose(taken: &[u16]) -> u16 {
    (FIRST_PORT..).find(|port| !taken.contains(port)).unwrap_or(FIRST_PORT)
}
