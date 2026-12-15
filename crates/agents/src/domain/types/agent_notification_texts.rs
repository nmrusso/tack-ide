/// The texts of the subagent OS notifications, in the user's language. They come from the UI's
/// translations (never written in Rust); until the UI sets them, no notification is sent.
///
/// `silent`: the body when a subagent goes silent; `{minutes}` in it is replaced by how long it
/// has been quiet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentNotificationTexts {
    pub silent: String,
}

impl AgentNotificationTexts {
    pub const MINUTES: &'static str = "{minutes}";

    /// The silent body for a subagent quiet for `minutes`.
    pub fn silent_body(&self, minutes: u64) -> String {
        self.silent.replace(Self::MINUTES, &minutes.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minutes_are_filled_in() {
        let texts = AgentNotificationTexts {
            silent: "No activity for {minutes} min".to_owned(),
        };
        assert_eq!(texts.silent_body(12), "No activity for 12 min");
    }
}
