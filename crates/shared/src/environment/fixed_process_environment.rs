use std::sync::Arc;

use crate::environment::process_environment::ProcessEnvironment;

/// A `ProcessEnvironment` known up front (tests, or a search path given as is).
#[derive(Debug, Clone)]
pub struct FixedProcessEnvironment {
    variables: Arc<[(String, String)]>,
}

impl FixedProcessEnvironment {
    pub fn new(variables: Vec<(String, String)>) -> Self {
        Self {
            variables: variables.into(),
        }
    }
}

impl ProcessEnvironment for FixedProcessEnvironment {
    fn variables(&self) -> Arc<[(String, String)]> {
        self.variables.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_path_is_the_last_path_variable_or_empty() {
        let environment = FixedProcessEnvironment::new(vec![
            ("PATH".to_owned(), "/a".to_owned()),
            ("HOME".to_owned(), "/h".to_owned()),
            ("PATH".to_owned(), "/b:/c".to_owned()),
        ]);

        assert_eq!(environment.path(), "/b:/c");
        assert_eq!(FixedProcessEnvironment::new(Vec::new()).path(), "");
    }
}
