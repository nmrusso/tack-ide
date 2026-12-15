/// The subagent a request came from (Claude's `agent_id` and `agent_type`), with what it was
/// asked to do (the description of the `Agent` call that launched it), when known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestingAgent {
    pub agent_id: String,
    pub agent_type: Option<String>,
    pub description: Option<String>,
}

impl RequestingAgent {
    /// What the user knows it by: what it was asked to do, else its type.
    pub fn label(&self) -> Option<&str> {
        self.description
            .as_deref()
            .or(self.agent_type.as_deref())
            .filter(|label| !label.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_label_is_what_it_was_asked_else_its_type() {
        let agent = |agent_type: Option<&str>, description: Option<&str>| RequestingAgent {
            agent_id: "a1".to_owned(),
            agent_type: agent_type.map(str::to_owned),
            description: description.map(str::to_owned),
        };

        assert_eq!(
            agent(Some("Explore"), Some("Map it")).label(),
            Some("Map it")
        );
        assert_eq!(agent(Some("Explore"), None).label(), Some("Explore"));
        assert_eq!(agent(Some(""), None).label(), None);
        assert_eq!(agent(None, None).label(), None);
    }
}
