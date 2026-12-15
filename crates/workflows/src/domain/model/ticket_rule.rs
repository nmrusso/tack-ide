use regex::Regex;

use crate::domain::model::ticket_ref::TicketRef;
use crate::domain::types::workflow_error::WorkflowError;

/// How the profile derives the ticket from a branch: a regex whose `id` group (or whole match,
/// without one) is the ticket, and an optional link with `{id}`.
#[derive(Debug, Clone)]
pub struct TicketRule {
    from_branch: Regex,
    url: Option<String>,
}

impl TicketRule {
    pub fn new(from_branch: &str, url: Option<String>) -> Result<Self, WorkflowError> {
        let from_branch = Regex::new(from_branch).map_err(|error| {
            WorkflowError::InvalidProfile(format!("ticket `from_branch` regex: {error}"))
        })?;
        Ok(Self { from_branch, url })
    }

    /// The ticket of `branch`, if it matches.
    pub fn ticket_for(&self, branch: &str) -> Option<TicketRef> {
        let captures = self.from_branch.captures(branch)?;
        let id = captures
            .name("id")
            .or_else(|| captures.get(0))?
            .as_str()
            .to_owned();
        if id.is_empty() {
            return None;
        }
        Some(self.reference(id))
    }

    /// Ticket `id` (found some other way: a folder), with the profile's link.
    pub fn reference(&self, id: String) -> TicketRef {
        let url = self.url.as_ref().map(|url| url.replace("{id}", &id));
        TicketRef { id, url }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_id_group_of_a_matching_branch() {
        let rule = TicketRule::new(r"^(?P<id>[A-Z]+-\d+)(-.*)?$", None).expect("valid");
        let ticket = rule.ticket_for("ABC-12-login").expect("match");
        assert_eq!(ticket.id, "ABC-12");
        assert_eq!(ticket.url, None);
        assert_eq!(rule.ticket_for("main"), None);
    }

    #[test]
    fn without_an_id_group_the_whole_match_is_the_ticket() {
        let rule = TicketRule::new(r"m\d+-[a-z]+", None).expect("valid");
        assert_eq!(
            rule.ticket_for("feat/m7-workflows").map(|ticket| ticket.id),
            Some("m7-workflows".to_owned())
        );
    }

    #[test]
    fn fills_the_link_with_the_id() {
        let rule = TicketRule::new(
            r"^(?P<id>[A-Z]+-\d+)$",
            Some("https://tracker.example.com/issue/{id}".to_owned()),
        )
        .expect("valid");
        assert_eq!(
            rule.ticket_for("ABC-1").and_then(|ticket| ticket.url),
            Some("https://tracker.example.com/issue/ABC-1".to_owned())
        );
    }

    #[test]
    fn a_ticket_found_elsewhere_gets_the_link_too() {
        let rule = TicketRule::new(
            r"^(?P<id>[A-Z]+-\d+)$",
            Some("https://tracker.example.com/issue/{id}".to_owned()),
        )
        .expect("valid");
        assert_eq!(
            rule.reference("ABC-9".to_owned()).url.as_deref(),
            Some("https://tracker.example.com/issue/ABC-9")
        );
    }

    #[test]
    fn an_empty_match_is_no_ticket() {
        let rule = TicketRule::new(r"^(?P<id>[A-Z]*)", None).expect("valid");
        assert_eq!(rule.ticket_for("main"), None);
    }

    #[test]
    fn rejects_an_invalid_regex() {
        let error = TicketRule::new("(", None).expect_err("invalid");
        assert!(
            matches!(error, WorkflowError::InvalidProfile(_)),
            "{error:?}"
        );
    }
}
