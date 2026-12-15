/// The ticket a branch works on, with its link when the profile has a tracker URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketRef {
    pub id: String,
    pub url: Option<String>,
}
