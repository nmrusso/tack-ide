//! Fixture: the dev-only test-support crate. Loose files, public items and `std::fs` would
//! each break a rule in a module crate; it is not scanned.

mod scratch;

pub use scratch::scratch_dir;
