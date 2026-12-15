pub enum SessionStatus {
    Running,
    Waiting,
}

// The domain may keep its unit tests in a sibling `session_status/tests.rs`.
#[cfg(test)]
mod tests;
