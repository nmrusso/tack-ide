pub struct Session;

impl Session {
    pub fn is_open(&self) -> bool {
        true
    }
}

// Allowed: the domain keeps its unit tests in a sibling `session/tests.rs`.
#[cfg(test)]
mod tests;

#[cfg(test)]
mod inline {
    #[test]
    fn opens() {}
}
