/// A domain service: its rule stays inside the module.
pub struct SessionNamer;

impl SessionNamer {
    pub fn next(&self, taken: usize) -> String {
        format!("Session {}", taken + 1)
    }
}
