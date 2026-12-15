// Offenders: lib.rs re-exporting internals, exposing a whole layer and defining a public item.
pub mod domain;
mod application;
pub mod wiring;

pub use application::handlers::rename_session_handler::RenameSessionHandler;
pub use domain::events::session_renamed::SessionRenamed;
// A domain service (not a port: no trait) is not contract.
pub use domain::services::session_namer::SessionNamer;
// A view is contract: not an offender.
pub use application::mappers::session_view::SessionView;

pub struct Leak;
