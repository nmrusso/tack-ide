use crate::layout::{APPLICATION, DOMAIN, INFRASTRUCTURE, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "event-handlers-only-dispatch";

/// Repositories, services (domain and application), application ports and infrastructure.
const FORBIDDEN: [&[&str]; 5] = [
    &[INFRASTRUCTURE],
    &[DOMAIN, "repositories"],
    &[DOMAIN, "services"],
    &[APPLICATION, "services"],
    &[APPLICATION, "ports"],
];

/// An event handler receives an event, builds one command and calls its handler; nothing else.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if !file.is_file_of_sublayer(PRESENTATION, "event_handlers") {
        return Vec::new();
    }
    super::forbid_local(NAME, file, &FORBIDDEN, |target| {
        format!("an event handler must not use `{target}`; build one command and call its handler")
    })
}
