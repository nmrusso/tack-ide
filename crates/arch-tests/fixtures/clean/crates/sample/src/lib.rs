//! A well-formed module crate: exercises every form the rules must accept.
mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::rename_session_command::RenameSessionCommand;
// Views are contract: other modules' commands and views may name them (TECHNICAL.md §3.6).
pub use application::mappers::session_view::SessionView;
pub use application::ports::notifier::Notifier;
pub use domain::events::*;
pub use domain::model::session::Session;
pub use domain::repositories::session_repository::SessionRepository;
// A port in `domain::services` (a trait) is contract.
pub use domain::services::session_clock::SessionClock;
pub use domain::types::session_status::SessionStatus;
pub use presentation::commands::rename_session::rename_session;
pub use shared::Id;

pub(crate) struct Internal;
