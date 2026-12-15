use crate::domain::types::path_variable::PathVariable;

/// The values artifact paths are resolved with, for one branch, session and feature.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathVariables {
    pub ticket: Option<String>,
    pub branch: Option<String>,
    pub session_name: Option<String>,
    /// The feature folder's name (`[feature]` of the profile).
    pub feature: Option<String>,
}

impl PathVariables {
    pub(crate) fn get(&self, variable: PathVariable) -> Option<&str> {
        match variable {
            PathVariable::Ticket => self.ticket.as_deref(),
            PathVariable::Branch => self.branch.as_deref(),
            PathVariable::SessionName => self.session_name.as_deref(),
            PathVariable::Feature => self.feature.as_deref(),
        }
    }
}
