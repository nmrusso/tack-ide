// Offender: a unit struct used only as a namespace for associated functions.
pub struct SessionNamer;

impl SessionNamer {
    pub fn name(index: usize) -> String {
        format!("session {index}")
    }

    pub const PREFIX: &str = "session";
}
